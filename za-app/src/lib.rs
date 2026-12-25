#![no_std]
#![allow(warnings)]

mod glyphs_msdf;
use glyphs_msdf::FONT_GLYPHS;

use core::ffi::{c_int, c_void};
use core::mem::MaybeUninit;
use core::sync::atomic::{
    AtomicBool, AtomicI32, AtomicPtr, AtomicU32, AtomicU64, AtomicU8, Ordering,
};

use za_gles::font::BitmapFont;
use za_gles::{BackdropParams, BackdropRenderer, BatchRenderer, GlContext, RoundedRenderer};
use za_math::Mat4;
use za_sys::NativeWindow;
use za_audio::{AudioOutput, UiSound, UiSynth};
use za_xmb::{TouchAction, XmbState};

// Lock-free UI sound queue (0=none, 1=Startup, 2=Tick, 3=Select, 4=Confirm, 5=Toggle)
static PENDING_SOUND: AtomicU8 = AtomicU8::new(0);
static AUDIO_INIT: AtomicBool = AtomicBool::new(false);
static mut UI_AUDIO: Option<AudioOutput> = None;
static mut UI_SYNTH: UiSynth = UiSynth::new(44100.0);
static mut AUDIO_BUF: [i16; 735] = [0; 735]; // ~16.6 ms per frame at 44.1 kHz
static mut AUDIO_POS: usize = 0;
static mut AUDIO_LEN: usize = 0;

#[inline]
fn queue_ui_sound(code: u8) {
    PENDING_SOUND.store(code, Ordering::Release);
}

#[inline]
fn decode_ui_sound(code: u8) -> Option<UiSound> {
    match code {
        1 => Some(UiSound::Startup),
        2 => Some(UiSound::Tick),
        3 => Some(UiSound::Select),
        4 => Some(UiSound::Confirm),
        5 => Some(UiSound::Toggle),
        _ => None,
    }
}

// ===== LOGGING =====
#[macro_export]
macro_rules! logfox {
    ($tag:expr, $msg:expr) => {
        {
            za_sys::android_log(za_sys::LogLevel::Info, $tag, $msg);
        }
    };
    ($tag:expr, $($arg:tt)*) => {
        {
            use core::fmt::Write;
            let mut buf = heapless::String::<256>::new();
            let _ = core::write!(buf, $($arg)*);
            za_sys::android_log(za_sys::LogLevel::Info, $tag, buf.as_str());
        }
    };
}

// ===== STATE =====
static RUNNING: AtomicBool = AtomicBool::new(false);
static WIDTH: AtomicI32 = AtomicI32::new(0);
static HEIGHT: AtomicI32 = AtomicI32::new(0);
static FRAME_COUNT: AtomicU32 = AtomicU32::new(0);
static INITIALIZED: AtomicBool = AtomicBool::new(false);
static FRAME_LOCK: AtomicBool = AtomicBool::new(false);
static NEED_MAKE_CURRENT: AtomicBool = AtomicBool::new(false);

// v2 theme & particle shake state (zero-alloc)
static THEME_OLED: AtomicBool = AtomicBool::new(false); // false = Frost Gray, true = Pure Black OLED
static SHAKE_ENERGY: AtomicU32 = AtomicU32::new(0);     // fixed-point * 1000

static CURRENT_FPS: AtomicU32 = AtomicU32::new(0);
static FPS_FRAMES: AtomicU32 = AtomicU32::new(0);
static FPS_LAST_NS: AtomicU64 = AtomicU64::new(0);

static CLOCK_HOUR: AtomicI32 = AtomicI32::new(0);
static CLOCK_MIN: AtomicI32 = AtomicI32::new(0);
static BATTERY_PCT: AtomicI32 = AtomicI32::new(-1);

fn now_ns() -> u64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe {
        libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts);
    }
    (ts.tv_sec as u64) * 1_000_000_000 + (ts.tv_nsec as u64)
}

struct FrameLockGuard;
impl FrameLockGuard {
    fn try_acquire() -> Option<Self> {
                if FRAME_LOCK
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_ok()
        {
            Some(FrameLockGuard)
        } else {
            None
        }
    }
}
impl Drop for FrameLockGuard {
    fn drop(&mut self) {
        FRAME_LOCK.store(false, Ordering::Release);
    }
}

static XMB_STATE: XmbState = XmbState::new();

static mut GL_CTX_STORAGE: MaybeUninit<GlContext> = MaybeUninit::uninit();
static GL_CTX: AtomicPtr<GlContext> = AtomicPtr::new(core::ptr::null_mut());

static mut BACKDROP_STORAGE: MaybeUninit<BackdropRenderer> = MaybeUninit::uninit();
static BACKDROP: AtomicPtr<BackdropRenderer> = AtomicPtr::new(core::ptr::null_mut());

static mut ROUNDED_STORAGE: MaybeUninit<RoundedRenderer> = MaybeUninit::uninit();
static ROUNDED: AtomicPtr<RoundedRenderer> = AtomicPtr::new(core::ptr::null_mut());

static mut BATCH_STORAGE: MaybeUninit<BatchRenderer<2048, 3072>> = MaybeUninit::uninit();
static BATCH: AtomicPtr<BatchRenderer<2048, 3072>> = AtomicPtr::new(core::ptr::null_mut());

// --- Font atlas ---
static FONT_ATLAS_BYTES: &[u8] = include_bytes!("../../assets/font_msdf.rgba");
const FONT_ATLAS_W: i32 = 1024;
const FONT_ATLAS_H: i32 = 1024;

static mut FONT_STORAGE: MaybeUninit<BitmapFont> = MaybeUninit::uninit();
static FONT: AtomicPtr<BitmapFont> = AtomicPtr::new(core::ptr::null_mut());

// ===== JNI EXPORTS =====
#[no_mangle]
pub extern "C" fn Java_com_versonr7_zavogles_ZavoglesActivity_nativeOnRenderThreadExit(
    _env: *mut c_void,
    _class: *mut c_void,
) {
    // 1. Mark state inactive first so no frame starts during teardown
    RUNNING.store(false, Ordering::Release);
    INITIALIZED.store(false, Ordering::Release);
    NEED_MAKE_CURRENT.store(false, Ordering::Release);

    let _guard = FrameLockGuard::try_acquire();

    unsafe {
        let ctx_ptr = GL_CTX.swap(core::ptr::null_mut(), Ordering::AcqRel);
        let has_current = if !ctx_ptr.is_null() {
            match (*ctx_ptr).make_current() {
                Ok(()) => true,
                Err(e) => {
                    logfox!("ZAVOGLES", "WARN: make_current failed on exit: {}", e);
                    false
                }
            }
        } else {
            false
        };

        // 2. Atomically take ownership (zero double-drop risk)
        if !FONT.swap(core::ptr::null_mut(), Ordering::AcqRel).is_null() && has_current {
            core::ptr::drop_in_place(FONT_STORAGE.as_mut_ptr());
        }
        if !BATCH.swap(core::ptr::null_mut(), Ordering::AcqRel).is_null() && has_current {
            core::ptr::drop_in_place(BATCH_STORAGE.as_mut_ptr());
        }
        if !ROUNDED.swap(core::ptr::null_mut(), Ordering::AcqRel).is_null() && has_current {
            core::ptr::drop_in_place(ROUNDED_STORAGE.as_mut_ptr());
        }
        if !BACKDROP.swap(core::ptr::null_mut(), Ordering::AcqRel).is_null() && has_current {
            core::ptr::drop_in_place(BACKDROP_STORAGE.as_mut_ptr());
        }

        // 3. Drop GL context last
        if !ctx_ptr.is_null() {
            core::ptr::drop_in_place(GL_CTX_STORAGE.as_mut_ptr());
        }
    }
}

#[no_mangle]
pub extern "C" fn Java_com_versonr7_zavogles_ZavoglesActivity_nativeOnCreate(
    _env: *mut c_void,
    _class: *mut c_void,
) {
    logfox!("ZAVOGLES", "Native onCreate");
}

#[no_mangle]
pub extern "C" fn Java_com_versonr7_zavogles_ZavoglesActivity_nativeOnSurfaceCreated(
    _env: *mut c_void,
    _class: *mut c_void,
    surface: *mut c_void,
) {
    logfox!("ZAVOGLES", "Native surfaceCreated");
    unsafe {
        let anw = za_sys::ANativeWindow_fromSurface(_env, surface);
        if anw.is_null() {
            return;
        }

        if let Some(win) = NativeWindow::from_raw(anw) {
            let w = win.width();
            let h = win.height();

            let ctx_ptr = GL_CTX.load(Ordering::Acquire);
            if ctx_ptr.is_null() {
                match GlContext::from_window(win) {
                    Ok(ctx) => {
                        GL_CTX_STORAGE.write(ctx);
                        GL_CTX.store(GL_CTX_STORAGE.as_mut_ptr(), Ordering::Release);
                        NEED_MAKE_CURRENT.store(true, Ordering::Release);
                        logfox!("ZAVOGLES", "EGL context created");
                    }
                    Err(e) => {
                        logfox!("ZAVOGLES", "ERROR: GlContext failed: {}", e);
                        return;
                    }
                }
            } else {
                let ctx = &mut *ctx_ptr;
                if let Err(e) = ctx.update_surface(win) {
                    logfox!("ZAVOGLES", "ERROR: update_surface failed: {}", e);
                    return;
                }
                NEED_MAKE_CURRENT.store(true, Ordering::Release);
            }

            WIDTH.store(w, Ordering::Release);
            HEIGHT.store(h, Ordering::Release);
            INITIALIZED.store(true, Ordering::Release);
            RUNNING.store(true, Ordering::Release);
        }
    }
}

#[no_mangle]
pub extern "C" fn Java_com_versonr7_zavogles_ZavoglesActivity_nativeOnSurfaceChanged(
    _env: *mut c_void,
    _class: *mut c_void,
    width: i32,
    height: i32,
) {
    logfox!("ZAVOGLES", "Native surfaceChanged: {}x{}", width, height);
    WIDTH.store(width, Ordering::Release);
    HEIGHT.store(height, Ordering::Release);
}

#[no_mangle]
pub extern "C" fn Java_com_versonr7_zavogles_ZavoglesActivity_nativeOnSurfaceDestroyed(
    _env: *mut c_void,
    _class: *mut c_void,
) {
    logfox!("ZAVOGLES", "Native surfaceDestroyed");
    RUNNING.store(false, Ordering::Release);
}

#[no_mangle]
pub extern "C" fn Java_com_versonr7_zavogles_ZavoglesActivity_nativeOnPause(
    _env: *mut c_void,
    _class: *mut c_void,
) {
    logfox!("ZAVOGLES", "Native onPause");
    RUNNING.store(false, Ordering::Release);
}

#[no_mangle]
pub extern "C" fn Java_com_versonr7_zavogles_ZavoglesActivity_nativeOnResume(
    _env: *mut c_void,
    _class: *mut c_void,
) {
    logfox!("ZAVOGLES", "Native onResume");
    if !GL_CTX.load(Ordering::Acquire).is_null() {
        RUNNING.store(true, Ordering::Release);
    }
}

#[no_mangle]
pub extern "C" fn Java_com_versonr7_zavogles_ZavoglesActivity_nativeOnDestroy(
    _env: *mut c_void,
    _class: *mut c_void,
) {
    logfox!("ZAVOGLES", "Native onDestroy");
    RUNNING.store(false, Ordering::Release);
}

#[no_mangle]
pub extern "C" fn Java_com_versonr7_zavogles_ZavoglesActivity_nativeOnTouch(
    _env: *mut c_void,
    _class: *mut c_void,
    x: f32,
    y: f32,
    action: i32,
) {
    if action == 0 {
        let w = WIDTH.load(Ordering::Acquire) as f32;
        let h = HEIGHT.load(Ordering::Acquire) as f32;
        if w > 0.0 && h > 0.0 {
            match XMB_STATE.handle_touch_xy(x, y, w, h) {
                TouchAction::TabChanged(t) => {
                    queue_ui_sound(3); // Select
                    logfox!("ZAVOGLES", "Tab: {}", t);
                }
                TouchAction::GameSelected(g) => {
                    queue_ui_sound(2); // Tick
                    logfox!("ZAVOGLES", "Selected game: {}", g);
                }
                TouchAction::PlayGame(g) => {
                    queue_ui_sound(4); // Confirm
                    logfox!("ZAVOGLES", "Play game requested: {}", g);
                }
                TouchAction::ImportRom => {
                    queue_ui_sound(3); // Select
                    logfox!("ZAVOGLES", "Import ROM requested");
                }
                TouchAction::SettingChanged(s) => {
                    queue_ui_sound(5); // Toggle
                    logfox!("ZAVOGLES", "Setting changed: {}", s);
                }
                TouchAction::None => {}
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn Java_com_versonr7_zavogles_ZavoglesActivity_nativeOnShake(
    _env: *mut c_void,
    _class: *mut c_void,
    intensity: f32,
) {
    let val = (intensity * 1000.0).clamp(0.0, 3500.0) as u32;
    SHAKE_ENERGY.fetch_max(val, Ordering::AcqRel);
}

#[no_mangle]
pub extern "C" fn Java_com_versonr7_zavogles_ZavoglesActivity_nativeOnSystemInfo(
    _env: *mut c_void,
    _class: *mut c_void,
    hour: i32,
    minute: i32,
    battery_pct: i32,
) {
    CLOCK_HOUR.store(hour.clamp(0, 23), Ordering::Release);
    CLOCK_MIN.store(minute.clamp(0, 59), Ordering::Release);
    BATTERY_PCT.store(battery_pct.clamp(-1, 100), Ordering::Release);
}

#[no_mangle]
pub extern "C" fn Java_com_versonr7_zavogles_ZavoglesActivity_nativeOnFrame(
    _env: *mut c_void,
    _class: *mut c_void,
) {
    let _guard = match FrameLockGuard::try_acquire() {
        Some(g) => g,
        None => return,
    };

    if !RUNNING.load(Ordering::Acquire) {
        return;
    }

    unsafe {
        let ctx_ptr = GL_CTX.load(Ordering::Acquire);
        if ctx_ptr.is_null() {
            return;
        }

        let ctx = &mut *ctx_ptr;

        if NEED_MAKE_CURRENT.swap(false, Ordering::AcqRel) {
            if let Err(e) = ctx.make_current() {
                logfox!("ZAVOGLES", "ERROR: make_current failed: {}", e);
                NEED_MAKE_CURRENT.store(true, Ordering::Release);
                return;
            }
            ctx.setup_gl_state();
        }

        // Lazy-init BackdropRenderer on render thread
        if BACKDROP.load(Ordering::Acquire).is_null() {
            match BackdropRenderer::new() {
                Ok(bd) => {
                    BACKDROP_STORAGE.write(bd);
                    BACKDROP.store(BACKDROP_STORAGE.as_mut_ptr(), Ordering::Release);
                    logfox!("ZAVOGLES", "BackdropRenderer created");
                }
                Err(e) => {
                    logfox!("ZAVOGLES", "ERROR: BackdropRenderer failed: {}", e);
                }
            }
        }

        let batch_ptr = BATCH.load(Ordering::Acquire);
        if batch_ptr.is_null() {
            match BatchRenderer::<2048, 3072>::new() {
                Ok(batch) => {
                    BATCH_STORAGE.write(batch);
                    BATCH.store(BATCH_STORAGE.as_mut_ptr(), Ordering::Release);
                    logfox!("ZAVOGLES", "BatchRenderer created on render thread");
                }
                Err(e) => {
                    logfox!("ZAVOGLES", "ERROR: BatchRenderer failed: {}", e);
                    return;
                }
            }
        }

        let batch = &mut *BATCH.load(Ordering::Acquire);

        let w = WIDTH.load(Ordering::Acquire) as f32;
        let h = HEIGHT.load(Ordering::Acquire) as f32;

        ctx.update_viewport(w as i32, h as i32);
        ctx.clear();

        let frame = FRAME_COUNT.fetch_add(1, Ordering::Relaxed);

                      // Measure real FPS once per second (zero-alloc, thread-safe)
        let t_now = now_ns();
        let fps_frames = FPS_FRAMES.fetch_add(1, Ordering::Relaxed) + 1;
        let last_ns = FPS_LAST_NS.load(Ordering::Relaxed);
        if last_ns == 0 {
            FPS_LAST_NS.store(t_now, Ordering::Relaxed);
        } else if t_now.saturating_sub(last_ns) >= 1_000_000_000 {
            let elapsed_ns = t_now.saturating_sub(last_ns);
            let fps = ((fps_frames as u64) * 1_000_000_000 / elapsed_ns) as u32;
            CURRENT_FPS.store(fps, Ordering::Release);
            FPS_FRAMES.store(0, Ordering::Relaxed);
            FPS_LAST_NS.store(t_now, Ordering::Relaxed);
        }

        // Compute time in f64 and wrap cleanly so u_time never drifts even after days
        let time_f64 = (frame as f64) / 60.0;
        let time = (time_f64 % 3200.0) as f32;

        // --- UI Audio Engine (pure no_std procedural synth -> AAudio 44.1 kHz) ---
        unsafe {
            if !AUDIO_INIT.swap(true, Ordering::AcqRel) {
                match AudioOutput::new(44100) {
                    Ok(out) => {
                        UI_AUDIO = Some(out);
                        UI_SYNTH.trigger(UiSound::Startup);
                        logfox!("ZAVOGLES", "UI Audio initialized (AAudio 44.1kHz)");
                    }
                    Err(e) => {
                        logfox!("ZAVOGLES", "UI Audio init failed: {}", e);
                    }
                }
            }
            if let Some(out) = UI_AUDIO.as_mut() {
                if let Some(snd) = decode_ui_sound(PENDING_SOUND.swap(0, Ordering::AcqRel)) {
                    UI_SYNTH.trigger(snd);
                }
                if AUDIO_POS >= AUDIO_LEN {
                    UI_SYNTH.fill_i16(&mut AUDIO_BUF);
                    AUDIO_POS = 0;
                    AUDIO_LEN = AUDIO_BUF.len();
                }
                let written = out.write_i16(&AUDIO_BUF[AUDIO_POS..AUDIO_LEN]);
                if written > 0 {
                    AUDIO_POS += written as usize;
                }
            }
        }

        let matrix = Mat4::ortho(0.0, w, h, 0.0, -1.0, 1.0);

        // --- ZAVOGLES v2 BACKDROP (Frost Gray / OLED Black + Silk Wave + Particles) ---
        let shake_raw = SHAKE_ENERGY
    .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| Some((v * 94) / 100))
    .unwrap_or(0);

        let bd_ptr = BACKDROP.load(Ordering::Acquire);
        if !bd_ptr.is_null() {
            let backdrop = &*bd_ptr;
                        let params = BackdropParams {
                theme: if XMB_STATE.is_oled() { 1.0 } else { 0.0 },
                wave_amp: XMB_STATE.wave_amp(),
                particle_density: XMB_STATE.particle_density(),
                shake: (shake_raw as f32) / 1000.0,
            };
            backdrop.draw(w, h, time, &params);
        }

                // Lazy-init RoundedRenderer on render thread
        if ROUNDED.load(Ordering::Acquire).is_null() {
            match RoundedRenderer::new() {
                Ok(r) => {
                    ROUNDED_STORAGE.write(r);
                    ROUNDED.store(ROUNDED_STORAGE.as_mut_ptr(), Ordering::Release);
                    logfox!("ZAVOGLES", "RoundedRenderer created");
                }
                Err(e) => {
                    logfox!("ZAVOGLES", "ERROR: RoundedRenderer failed: {}", e);
                }
            }
        }

        // --- PS5 SDF ROUNDED UI ---
        let r_ptr = ROUNDED.load(Ordering::Acquire);
        if !r_ptr.is_null() {
            let rounded = &*r_ptr;
            za_xmb::draw_xmb_rounded(rounded, &matrix, &XMB_STATE, w, h);
        }

        // --- LOAD FONT IF NEEDED ---
        let font_ptr2 = FONT.load(Ordering::Acquire);
        if font_ptr2.is_null() {
            match BitmapFont::from_atlas_data(
                FONT_ATLAS_BYTES,
                FONT_ATLAS_W,
                FONT_ATLAS_H,
                FONT_GLYPHS,
                60.0,
            ) {
                Ok(font) => {
                    FONT_STORAGE.write(font);
                    FONT.store(FONT_STORAGE.as_mut_ptr(), Ordering::Release);
                    logfox!("ZAVOGLES", "Font loaded successfully");
                }
                Err(e) => {
                    logfox!("ZAVOGLES", "Font init failed: {}", e);
                }
            }
        }

        // --- UI TEXT ---
        let font_ptr_final = FONT.load(Ordering::Acquire);
        if !font_ptr_final.is_null() {
            let font = &*font_ptr_final;
            batch.begin_frame();
            batch.is_msdf = true;
            za_xmb::draw_xmb_text(batch, &XMB_STATE, font, w, h);
                      // Live Clock + Battery % (top bar open space)
            {
                use core::fmt::Write;
                let mut sys_buf = heapless::String::<24>::new();
                let hh = CLOCK_HOUR.load(Ordering::Acquire);
                let mm = CLOCK_MIN.load(Ordering::Acquire);
                let bat = BATTERY_PCT.load(Ordering::Acquire);
                if bat >= 0 {
                    let _ = core::write!(sys_buf, "{:02}:{:02}  {}%", hh, mm, bat);
                } else {
                    let _ = core::write!(sys_buf, "{:02}:{:02}", hh, mm);
                }
                let sys_scale = (h * 0.028) / font.line_height;
                batch.px_range = 8.0 * sys_scale;
                let sys_color = za_math::Color::new(0.82, 0.86, 0.92, 0.86);
                za_gles::font::draw_text(
                    batch,
                    font,
                    sys_buf.as_str(),
                    w * 0.285,
                    h * 0.080,
                    sys_scale,
                    sys_color,
                );
            }

            if XMB_STATE.fps_overlay() {
                use core::fmt::Write;
                let mut fps_buf = heapless::String::<16>::new();
                let _ = core::write!(fps_buf, "FPS: {}", CURRENT_FPS.load(Ordering::Acquire));
                let fps_scale = (h * 0.030) / font.line_height;
                batch.px_range = 8.0 * fps_scale;
                let tw = font.measure_text(fps_buf.as_str(), fps_scale);
                let fps_color = za_math::Color::new(0.82, 0.96, 0.85, 0.95);
                za_gles::font::draw_text(
                    batch,
                    font,
                    fps_buf.as_str(),
                    (w - tw) * 0.5,
                    h * 0.078,
                    fps_scale,
                    fps_color,
                );
            }
            batch.end_frame(&matrix, time, 0.0, 0.0);
        }

        // --- SWAP ---
        if RUNNING.load(Ordering::Acquire) {
            if let Err(e) = ctx.swap_buffers() {
                logfox!("ZAVOGLES", "ERROR: swap_buffers: {}", e);
            }
        }
    }
}

// ===== PANIC HANDLER =====
#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    if info.location().is_some() {
        za_sys::android_log(za_sys::LogLevel::Error, "ZAVOGLES", "PANIC! (see logcat)");
    } else {
        za_sys::android_log(za_sys::LogLevel::Error, "ZAVOGLES", "PANIC!");
    }
    unsafe { libc::abort() }
}

// ===== TESTS =====
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_running() {
        RUNNING.store(true, Ordering::Relaxed);
        assert!(RUNNING.load(Ordering::Relaxed));
    }

    #[test]
    fn test_frame_lock() {
        assert!(FRAME_LOCK
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Acquire)
            .is_ok());
        assert!(FRAME_LOCK
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Acquire)
            .is_err());
    }
}
