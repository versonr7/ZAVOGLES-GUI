#![no_std]
#![allow(warnings)]

use core::ffi::c_void;

// ==================== Android (AAudio) ====================
#[cfg(target_os = "android")]
mod backend {
    use super::*;

    #[repr(C)]
    struct AAudioStreamBuilder {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct AAudioStream {
        _private: [u8; 0],
    }

    const AAUDIO_OK: i32 = 0;
    const AAUDIO_DIRECTION_OUTPUT: i32 = 0;
    const AAUDIO_FORMAT_PCM_I16: i32 = 1;
    const AAUDIO_PERFORMANCE_MODE_LOW_LATENCY: i32 = 12;

    #[link(name = "aaudio")]
    extern "C" {
        fn AAudio_createStreamBuilder(builder: *mut *mut AAudioStreamBuilder) -> i32;
        fn AAudioStreamBuilder_delete(builder: *mut AAudioStreamBuilder) -> i32;
        fn AAudioStreamBuilder_setDirection(builder: *mut AAudioStreamBuilder, direction: i32);
        fn AAudioStreamBuilder_setSampleRate(builder: *mut AAudioStreamBuilder, sample_rate: i32);
        fn AAudioStreamBuilder_setChannelCount(builder: *mut AAudioStreamBuilder, channel_count: i32);
        fn AAudioStreamBuilder_setFormat(builder: *mut AAudioStreamBuilder, format: i32);
        fn AAudioStreamBuilder_setPerformanceMode(builder: *mut AAudioStreamBuilder, mode: i32);
        fn AAudioStreamBuilder_openStream(
            builder: *mut AAudioStreamBuilder,
            stream: *mut *mut AAudioStream,
        ) -> i32;
        fn AAudioStream_requestStart(stream: *mut AAudioStream) -> i32;
        fn AAudioStream_requestStop(stream: *mut AAudioStream) -> i32;
        fn AAudioStream_close(stream: *mut AAudioStream) -> i32;
        fn AAudioStream_write(
            stream: *mut AAudioStream,
            buffer: *const c_void,
            num_frames: i32,
            timeout_nanoseconds: i64,
        ) -> i32;
    }

    pub struct AudioOutput {
        stream: *mut AAudioStream,
    }

    impl AudioOutput {
        pub fn new(sample_rate: i32) -> Result<Self, i32> {
            unsafe {
                let mut builder: *mut AAudioStreamBuilder = core::ptr::null_mut();
                let res = AAudio_createStreamBuilder(&mut builder);
                if res != AAUDIO_OK || builder.is_null() {
                    return Err(res);
                }

                AAudioStreamBuilder_setDirection(builder, AAUDIO_DIRECTION_OUTPUT);
                AAudioStreamBuilder_setSampleRate(builder, sample_rate);
                AAudioStreamBuilder_setChannelCount(builder, 1); // Mono
                AAudioStreamBuilder_setFormat(builder, AAUDIO_FORMAT_PCM_I16);
                AAudioStreamBuilder_setPerformanceMode(builder, AAUDIO_PERFORMANCE_MODE_LOW_LATENCY);

                let mut stream: *mut AAudioStream = core::ptr::null_mut();
                let open_res = AAudioStreamBuilder_openStream(builder, &mut stream);
                AAudioStreamBuilder_delete(builder);

                if open_res != AAUDIO_OK || stream.is_null() {
                    return Err(open_res);
                }

                let start_res = AAudioStream_requestStart(stream);
                if start_res != AAUDIO_OK {
                    AAudioStream_close(stream);
                    return Err(start_res);
                }

                Ok(Self { stream })
            }
        }

        /// كتابة عينات PCM i16 أحادية (غير مانعة: timeout = 0)
        pub fn write_i16(&mut self, samples: &[i16]) -> i32 {
            if self.stream.is_null() || samples.is_empty() {
                return 0;
            }
            unsafe {
                AAudioStream_write(
                    self.stream,
                    samples.as_ptr() as *const c_void,
                    samples.len() as i32,
                    0,
                )
            }
        }
    }

    impl Drop for AudioOutput {
        fn drop(&mut self) {
            if !self.stream.is_null() {
                unsafe {
                    AAudioStream_requestStop(self.stream);
                    AAudioStream_close(self.stream);
                }
                self.stream = core::ptr::null_mut();
            }
        }
    }
}

// ==================== Stubs ready for Windows / Linux / macOS / iOS ====================
#[cfg(not(target_os = "android"))]
mod backend {
    pub struct AudioOutput;

    impl AudioOutput {
        pub fn new(_sample_rate: i32) -> Result<Self, i32> {
            Ok(Self)
        }

        pub fn write_i16(&mut self, samples: &[i16]) -> i32 {
            samples.len() as i32
        }
    }
}

pub use backend::AudioOutput;

// ==================== Pure no_std UI Synthesizer ====================

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UiSound {
    Startup,
    Tick,
    Select,
    Confirm,
    Toggle,
}

#[derive(Clone, Copy)]
struct Voice {
    active: bool,
    phase: f32,
    freq: f32,
    freq_end: f32,
    delay: u32,
    elapsed: u32,
    attack: u32,
    duration: u32,
    amp: f32,
}

impl Voice {
    const EMPTY: Self = Self {
        active: false,
        phase: 0.0,
        freq: 0.0,
        freq_end: 0.0,
        delay: 0,
        elapsed: 0,
        attack: 1,
        duration: 1,
        amp: 0.0,
    };
}

/// Fast pure-core sine approximation for phase in [0.0, 1.0).
/// Peak error < 0.001 — smooth, warm, and zero-dependency in no_std.
#[inline]
fn fast_sin(phase: f32) -> f32 {
    let p = phase - (phase as i32) as f32;
    let p = if p < 0.0 { p + 1.0 } else { p };
    let x = p * 2.0 - 1.0; // [-1.0, 1.0)
    let abs_x = if x < 0.0 { -x } else { x };
    let y = 4.0 * x * (1.0 - abs_x);
    let abs_y = if y < 0.0 { -y } else { y };
    0.225 * (y * abs_y - y) + y
}

#[inline]
fn wrap01(x: f32) -> f32 {
    let r = x - (x as i32) as f32;
    if r < 0.0 { r + 1.0 } else { r }
}

const MAX_VOICES: usize = 8;
const DELAY_LEN: usize = 8820; // ~200 ms at 44.1 kHz (fixed .bss buffer)

pub struct UiSynth {
    sample_rate: f32,
    voices: [Voice; MAX_VOICES],
    delay_buf: [i16; DELAY_LEN],
    delay_pos: usize,
    ambient_enabled: bool,
    amb_p1: f32,
    amb_p2: f32,
    amb_p3: f32,
    amb_lfo: f32,
}

impl UiSynth {
    pub const fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            voices: [Voice::EMPTY; MAX_VOICES],
            delay_buf: [0; DELAY_LEN],
            delay_pos: 0,
            ambient_enabled: true,
            amb_p1: 0.0,
            amb_p2: 0.0,
            amb_p3: 0.0,
            amb_lfo: 0.0,
        }
    }

    pub fn set_ambient(&mut self, enabled: bool) {
        self.ambient_enabled = enabled;
    }

    fn spawn(
        &mut self,
        freq: f32,
        freq_end: f32,
        delay_s: f32,
        attack_s: f32,
        dur_s: f32,
        amp: f32,
    ) {
        let sr = if self.sample_rate > 0.0 { self.sample_rate } else { 44100.0 };
        let attack = (attack_s * sr) as u32;
        let duration = (dur_s * sr) as u32;
        let v = Voice {
            active: true,
            phase: 0.0,
            freq,
            freq_end,
            delay: (delay_s * sr) as u32,
            elapsed: 0,
            attack: if attack < 1 { 1 } else { attack },
            duration: if duration < 2 { 2 } else { duration },
            amp,
        };

        // Pick first inactive slot, or steal the slot furthest through its envelope
        let mut best = 0usize;
        let mut best_prog = -1.0f32;
        for i in 0..MAX_VOICES {
            if !self.voices[i].active {
                self.voices[i] = v;
                return;
            }
            let prog = self.voices[i].elapsed as f32 / self.voices[i].duration as f32;
            if prog > best_prog {
                best_prog = prog;
                best = i;
            }
        }
        self.voices[best] = v;
    }

    pub fn trigger(&mut self, sound: UiSound) {
        match sound {
            UiSound::Startup => {
                // Warm glassy PS3/PS5-inspired Fmaj7 swell
                self.spawn(174.61, 174.61, 0.00, 0.25, 2.20, 0.16); // F3
                self.spawn(261.63, 261.63, 0.08, 0.22, 2.10, 0.12); // C4
                self.spawn(349.23, 349.23, 0.18, 0.20, 1.95, 0.11); // F4
                self.spawn(440.00, 440.00, 0.30, 0.18, 1.85, 0.09); // A4
                self.spawn(659.25, 659.25, 0.44, 0.20, 1.70, 0.07); // E5
            }
            UiSound::Tick => {
                // Soft glassy XMB cursor tick
                self.spawn(920.0, 700.0, 0.0, 0.0015, 0.038, 0.18);
            }
            UiSound::Select => {
                // Subtle tab/item selection chime
                self.spawn(587.33, 587.33, 0.0, 0.002, 0.10, 0.15); // D5
                self.spawn(1174.66, 1174.66, 0.0, 0.002, 0.08, 0.05); // D6 shimmer
            }
            UiSound::Confirm => {
                // Uplifting Play launch chord
                self.spawn(523.25, 523.25, 0.00, 0.008, 0.55, 0.14); // C5
                self.spawn(659.25, 659.25, 0.055, 0.008, 0.55, 0.12); // E5
                self.spawn(783.99, 783.99, 0.110, 0.010, 0.65, 0.12); // G5
            }
            UiSound::Toggle => {
                // Crisp soft pop for Settings / Grid-Row toggle
                self.spawn(440.0, 660.0, 0.0, 0.0015, 0.046, 0.16);
            }
        }
    }

    pub fn fill_i16(&mut self, out: &mut [i16]) {
        let sr = if self.sample_rate > 0.0 { self.sample_rate } else { 44100.0 };
        let inv_sr = 1.0 / sr;

        for s in out.iter_mut() {
            let mut mix = 0.0f32;

            // Active SFX / Startup voices
            for v in self.voices.iter_mut() {
                if !v.active {
                    continue;
                }
                if v.delay > 0 {
                    v.delay -= 1;
                    continue;
                }
                let t = v.elapsed as f32 / v.duration as f32;
                let freq = v.freq + (v.freq_end - v.freq) * t;

                let env = if v.elapsed < v.attack {
                    v.elapsed as f32 / v.attack as f32
                } else {
                    let rem = 1.0 - (v.elapsed - v.attack) as f32
                        / (v.duration - v.attack).max(1) as f32;
                    rem * rem // smooth quadratic decay, zero click
                };

                mix += fast_sin(v.phase) * env * v.amp;
                v.phase = wrap01(v.phase + freq * inv_sr);
                v.elapsed += 1;

                if v.elapsed >= v.duration {
                    v.active = false;
                }
            }

            // Very subtle breathing ambient pad
            if self.ambient_enabled {
                let lfo = 0.55 + 0.45 * fast_sin(self.amb_lfo);
                let pad = fast_sin(self.amb_p1) * 0.018
                    + fast_sin(self.amb_p2) * 0.012
                    + fast_sin(self.amb_p3) * 0.008;
                mix += pad * lfo;

                self.amb_p1 = wrap01(self.amb_p1 + 87.31 * inv_sr);  // F2
                self.amb_p2 = wrap01(self.amb_p2 + 130.81 * inv_sr); // C3
                self.amb_p3 = wrap01(self.amb_p3 + 220.00 * inv_sr); // A3
                self.amb_lfo = wrap01(self.amb_lfo + 0.11 * inv_sr);
            }

            // Soft 200 ms feedback echo for spacious console feel
            let delayed = self.delay_buf[self.delay_pos] as f32 / 32768.0;
            let wet = mix + delayed * 0.28;
            let d_clamped = wet.clamp(-0.98, 0.98);
            self.delay_buf[self.delay_pos] = (d_clamped * 32767.0) as i16;
            self.delay_pos = (self.delay_pos + 1) % DELAY_LEN;

            let final_sample = (mix + delayed * 0.24).clamp(-0.98, 0.98);
            *s = (final_sample * 28000.0) as i16;
        }
    }
}
