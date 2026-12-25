#![no_std]
#![allow(warnings)]

pub mod font;

use core::ffi::{c_char, c_int, c_void};
use za_math::{Color, Mat4, Rect, Vec2};

// ==================== EGL Constants ====================
pub const EGL_DEFAULT_DISPLAY: *mut c_void = 0 as *mut c_void;
pub const EGL_NO_CONTEXT: *mut c_void = 0 as *mut c_void;
pub const EGL_NO_SURFACE: *mut c_void = 0 as *mut c_void;
pub const EGL_NONE: c_int = 0x3038;
pub const EGL_WINDOW_BIT: c_int = 0x0004;
pub const EGL_OPENGL_ES2_BIT: c_int = 0x0004;
pub const EGL_RENDERABLE_TYPE: c_int = 0x3040;
pub const EGL_SURFACE_TYPE: c_int = 0x3033;
pub const EGL_RED_SIZE: c_int = 0x3024;
pub const EGL_GREEN_SIZE: c_int = 0x3023;
pub const EGL_BLUE_SIZE: c_int = 0x3022;
pub const EGL_ALPHA_SIZE: c_int = 0x3021;
pub const EGL_DEPTH_SIZE: c_int = 0x3025;
pub const EGL_STENCIL_SIZE: c_int = 0x3026;
pub const EGL_CONFIG_CAVEAT: c_int = 0x3027;
pub const EGL_OPENGL_ES3_BIT: c_int = 0x0040;
pub const EGL_CONTEXT_CLIENT_VERSION: c_int = 0x3098;

// ==================== GL Constants ====================
pub const GL_VERTEX_SHADER: c_int = 0x8B31;
pub const GL_FRAGMENT_SHADER: c_int = 0x8B30;
pub const GL_ARRAY_BUFFER: c_int = 0x8892;
pub const GL_ELEMENT_ARRAY_BUFFER: c_int = 0x8893;
pub const GL_STATIC_DRAW: c_int = 0x88E4;
pub const GL_DYNAMIC_DRAW: c_int = 0x88E8;
pub const GL_FLOAT: c_int = 0x1406;
pub const GL_UNSIGNED_BYTE: c_int = 0x1401;
pub const GL_UNSIGNED_SHORT: c_int = 0x1403;
pub const GL_RGBA: c_int = 0x1908;
pub const GL_TEXTURE_2D: c_int = 0x0DE1;
pub const GL_TEXTURE0: c_int = 0x84C0;
pub const GL_ACTIVE_TEXTURE: c_int = 0x84E0;
pub const GL_TEXTURE_MIN_FILTER: c_int = 0x2801;
pub const GL_TEXTURE_MAG_FILTER: c_int = 0x2800;
pub const GL_TEXTURE_WRAP_S: c_int = 0x2802;
pub const GL_TEXTURE_WRAP_T: c_int = 0x2803;
pub const GL_CLAMP_TO_EDGE: c_int = 0x812F;
pub const GL_LINEAR: c_int = 0x2601;
pub const GL_BLEND: c_int = 0x0BE2;
pub const GL_SRC_ALPHA: c_int = 0x0302;
pub const GL_ONE_MINUS_SRC_ALPHA: c_int = 0x0303;
pub const GL_COLOR_BUFFER_BIT: c_int = 0x00004000;
pub const GL_DEPTH_BUFFER_BIT: c_int = 0x00000100;
pub const GL_SCISSOR_TEST: c_int = 0x0C11;
pub const GL_TRIANGLES: c_int = 0x0004;
pub const GL_COMPILE_STATUS: c_int = 0x8B81;
pub const GL_LINK_STATUS: c_int = 0x8B82;
pub const GL_TRUE: c_int = 1;

// ==================== EGL FFI ====================
#[cfg(all(target_os = "android", not(feature = "mock"), not(test)))]
#[link(name = "GLESv2")]
#[link(name = "EGL")]
extern "C" {
    pub fn eglGetDisplay(display_id: *mut c_void) -> *mut c_void;
    pub fn eglInitialize(dpy: *mut c_void, major: *mut c_int, minor: *mut c_int) -> c_int;
    pub fn eglChooseConfig(
        dpy: *mut c_void,
        attrib_list: *const c_int,
        configs: *mut c_void,
        config_size: c_int,
        num_config: *mut c_int,
    ) -> c_int;
    pub fn eglCreateWindowSurface(
        dpy: *mut c_void,
        config: *mut c_void,
        win: *mut c_void,
        attrib_list: *const c_int,
    ) -> *mut c_void;
    pub fn eglCreateContext(
        dpy: *mut c_void,
        config: *mut c_void,
        share_context: *mut c_void,
        attrib_list: *const c_int,
    ) -> *mut c_void;
    pub fn eglMakeCurrent(
        dpy: *mut c_void,
        draw: *mut c_void,
        read: *mut c_void,
        ctx: *mut c_void,
    ) -> c_int;
    pub fn eglSwapBuffers(dpy: *mut c_void, surface: *mut c_void) -> c_int;
    pub fn eglDestroyContext(dpy: *mut c_void, ctx: *mut c_void) -> c_int;
    pub fn eglDestroySurface(dpy: *mut c_void, surface: *mut c_void) -> c_int;
    pub fn eglGetError() -> c_int;
}

#[cfg(any(not(target_os = "android"), feature = "mock", test))]
pub mod egl_mock {
    use super::*;
    use core::sync::atomic::{AtomicI32, Ordering};
    static NEXT: AtomicI32 = AtomicI32::new(1);

    pub unsafe fn eglGetDisplay(_: *mut c_void) -> *mut c_void {
        0x1 as *mut c_void
    }
    pub unsafe fn eglInitialize(_: *mut c_void, maj: *mut c_int, min: *mut c_int) -> c_int {
        *maj = 1;
        *min = 4;
        1
    }
    pub unsafe fn eglChooseConfig(
        _: *mut c_void,
        _: *const c_int,
        cfg: *mut c_void,
        _: c_int,
        n: *mut c_int,
    ) -> c_int {
        *n = 1;
        *(cfg as *mut usize) = 0xABC;
        1
    }
    pub unsafe fn eglCreateWindowSurface(
        _: *mut c_void,
        _: *mut c_void,
        _: *mut c_void,
        _: *const c_int,
    ) -> *mut c_void {
        NEXT.fetch_add(1, Ordering::Relaxed) as *mut c_void
    }
    pub unsafe fn eglCreateContext(
        _: *mut c_void,
        _: *mut c_void,
        _: *mut c_void,
        _: *const c_int,
    ) -> *mut c_void {
        NEXT.fetch_add(1, Ordering::Relaxed) as *mut c_void
    }
    pub unsafe fn eglMakeCurrent(
        _: *mut c_void,
        _: *mut c_void,
        _: *mut c_void,
        _: *mut c_void,
    ) -> c_int {
        1
    }
    pub unsafe fn eglSwapBuffers(_: *mut c_void, _: *mut c_void) -> c_int {
        1
    }
    pub unsafe fn eglDestroyContext(_: *mut c_void, _: *mut c_void) -> c_int {
        1
    }
    pub unsafe fn eglDestroySurface(_: *mut c_void, _: *mut c_void) -> c_int {
        1
    }
    pub unsafe fn eglGetError() -> c_int {
        0x3000
    }
}
#[cfg(any(not(target_os = "android"), feature = "mock", test))]
use egl_mock::*;

// ==================== GL FFI ====================
#[cfg(all(target_os = "android", not(feature = "mock"), not(test)))]
#[link(name = "GLESv2")]
#[link(name = "EGL")]
extern "C" {
    pub fn glUniform1i(location: c_int, v: c_int);
    pub fn glViewport(x: c_int, y: c_int, width: c_int, height: c_int);
    pub fn glUniform1f(location: c_int, v: f32);
    pub fn glUniform2f(location: c_int, x: f32, y: f32);
    pub fn glUniform4f(location: c_int, x: f32, y: f32, z: f32, w: f32);
    pub fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    pub fn glClear(mask: c_int);
    pub fn glEnable(cap: c_int);
    pub fn glDisable(cap: c_int);
    pub fn glBlendFunc(sfactor: c_int, dfactor: c_int);
    pub fn glScissor(x: c_int, y: c_int, width: c_int, height: c_int);
    pub fn glActiveTexture(texture: c_int);
    pub fn glCreateShader(ty: c_int) -> c_int;
    pub fn glShaderSource(
        shader: c_int,
        count: c_int,
        string: *const *const c_char,
        length: *const c_int,
    );
    pub fn glCompileShader(shader: c_int);
    pub fn glGetShaderiv(shader: c_int, pname: c_int, params: *mut c_int);
    pub fn glGetShaderInfoLog(
        shader: c_int,
        bufSize: c_int,
        length: *mut c_int,
        infoLog: *mut c_char,
    );
    pub fn glDeleteShader(shader: c_int);
    pub fn glCreateProgram() -> c_int;
    pub fn glDeleteProgram(program: c_int);
    pub fn glAttachShader(program: c_int, shader: c_int);
    pub fn glLinkProgram(program: c_int);
    pub fn glGetProgramiv(program: c_int, pname: c_int, params: *mut c_int);
    pub fn glGetProgramInfoLog(
        program: c_int,
        bufSize: c_int,
        length: *mut c_int,
        infoLog: *mut c_char,
    );
    pub fn glUseProgram(program: c_int);
    pub fn glGetUniformLocation(program: c_int, name: *const c_char) -> c_int;
    pub fn glUniformMatrix4fv(location: c_int, count: c_int, transpose: c_int, value: *const f32);
    pub fn glGenBuffers(n: c_int, buffers: *mut c_int);
    pub fn glBindBuffer(target: c_int, buffer: c_int);
    pub fn glBindAttribLocation(program: c_int, index: c_int, name: *const c_char);
    pub fn glBufferData(target: c_int, size: isize, data: *const c_void, usage: c_int);
    pub fn glDeleteBuffers(n: c_int, buffers: *const c_int);
    pub fn glGenTextures(n: c_int, textures: *mut c_int);
    pub fn glBindTexture(target: c_int, texture: c_int);
    pub fn glTexImage2D(
        target: c_int,
        level: c_int,
        internalformat: c_int,
        width: c_int,
        height: c_int,
        border: c_int,
        format: c_int,
        ty: c_int,
        pixels: *const c_void,
    );
    pub fn glTexParameteri(target: c_int, pname: c_int, param: c_int);
    pub fn glDeleteTextures(n: c_int, textures: *const c_int);
    pub fn glDrawElements(mode: c_int, count: c_int, ty: c_int, indices: *const c_void);
    pub fn glVertexAttribPointer(
        idx: c_int,
        size: c_int,
        ty: c_int,
        normalized: c_int,
        stride: c_int,
        ptr: *const c_void,
    );
    pub fn glEnableVertexAttribArray(idx: c_int);
    pub fn glDisableVertexAttribArray(idx: c_int);
}

#[cfg(any(not(target_os = "android"), feature = "mock", test))]
pub mod gl_mock {
    use super::*;
    use core::sync::atomic::{AtomicI32, Ordering};
    static NEXT: AtomicI32 = AtomicI32::new(100);

    pub unsafe fn glUniform1i(_: c_int, _: c_int) {}
    pub unsafe fn glViewport(_: c_int, _: c_int, _: c_int, _: c_int) {}
    pub unsafe fn glBindAttribLocation(_: c_int, _: c_int, _: *const c_char) {}
    pub unsafe fn glUniform1f(_: c_int, _: f32) {}
    pub unsafe fn glUniform2f(_: c_int, _: f32, _: f32) {}
    pub unsafe fn glUniform4f(_: c_int, _: f32, _: f32, _: f32, _: f32) {}
    pub unsafe fn glClearColor(_: f32, _: f32, _: f32, _: f32) {}
    pub unsafe fn glClear(_: c_int) {}
    pub unsafe fn glEnable(_: c_int) {}
    pub unsafe fn glDisable(_: c_int) {}
    pub unsafe fn glBlendFunc(_: c_int, _: c_int) {}
    pub unsafe fn glScissor(_: c_int, _: c_int, _: c_int, _: c_int) {}
    pub unsafe fn glActiveTexture(_: c_int) {}
    pub unsafe fn glCreateShader(_: c_int) -> c_int {
        NEXT.fetch_add(1, Ordering::Relaxed)
    }
    pub unsafe fn glShaderSource(_: c_int, _: c_int, _: *const *const c_char, _: *const c_int) {}
    pub unsafe fn glCompileShader(_: c_int) {}
    pub unsafe fn glGetShaderiv(_: c_int, _: c_int, params: *mut c_int) {
        *params = 1;
    }
    pub unsafe fn glGetShaderInfoLog(_: c_int, _: c_int, _: *mut c_int, _: *mut c_char) {}
    pub unsafe fn glDeleteShader(_: c_int) {}
    pub unsafe fn glDeleteProgram(_: c_int) {}
    pub unsafe fn glCreateProgram() -> c_int {
        NEXT.fetch_add(1, Ordering::Relaxed)
    }
    pub unsafe fn glAttachShader(_: c_int, _: c_int) {}
    pub unsafe fn glLinkProgram(_: c_int) {}
    pub unsafe fn glGetProgramiv(_: c_int, _: c_int, params: *mut c_int) {
        *params = 1;
    }
    pub unsafe fn glGetProgramInfoLog(_: c_int, _: c_int, _: *mut c_int, _: *mut c_char) {}
    pub unsafe fn glUseProgram(_: c_int) {}
    pub unsafe fn glGetUniformLocation(_: c_int, _: *const c_char) -> c_int {
        0
    }
    pub unsafe fn glUniformMatrix4fv(_: c_int, _: c_int, _: c_int, _: *const f32) {}
    pub unsafe fn glGenBuffers(n: c_int, buffers: *mut c_int) {
        for i in 0..n {
            *buffers.offset(i as isize) = NEXT.fetch_add(1, Ordering::Relaxed);
        }
    }
    pub unsafe fn glBindBuffer(_: c_int, _: c_int) {}
    pub unsafe fn glBufferData(_: c_int, _: isize, _: *const c_void, _: c_int) {}
    pub unsafe fn glDeleteBuffers(_: c_int, _: *const c_int) {}
    pub unsafe fn glGenTextures(n: c_int, textures: *mut c_int) {
        for i in 0..n {
            *textures.offset(i as isize) = NEXT.fetch_add(1, Ordering::Relaxed);
        }
    }
    pub unsafe fn glBindTexture(_: c_int, _: c_int) {}
    pub unsafe fn glTexImage2D(
        _: c_int,
        _: c_int,
        _: c_int,
        _: c_int,
        _: c_int,
        _: c_int,
        _: c_int,
        _: c_int,
        _: *const c_void,
    ) {
    }
    pub unsafe fn glTexParameteri(_: c_int, _: c_int, _: c_int) {}
    pub unsafe fn glDeleteTextures(_: c_int, _: *const c_int) {}
    pub unsafe fn glDrawElements(_: c_int, _: c_int, _: c_int, _: *const c_void) {}
    pub unsafe fn glVertexAttribPointer(
        _: c_int,
        _: c_int,
        _: c_int,
        _: c_int,
        _: c_int,
        _: *const c_void,
    ) {
    }
    pub unsafe fn glEnableVertexAttribArray(_: c_int) {}
    pub unsafe fn glDisableVertexAttribArray(_: c_int) {}
}
#[cfg(any(not(target_os = "android"), feature = "mock", test))]
use gl_mock::*;

// ==================== EGL Types ====================
pub struct EglDisplay {
    handle: *mut c_void,
    pub config: *mut c_void,
}

impl EglDisplay {
    pub fn get_default() -> Result<Self, i32> {
        let h = unsafe { eglGetDisplay(EGL_DEFAULT_DISPLAY) };
        if h.is_null() {
            return Err(0x3008);
        }
        Ok(Self {
            handle: h,
            config: core::ptr::null_mut(),
        })
    }
    pub fn initialize(&mut self) -> Result<(i32, i32), i32> {
        let mut maj: c_int = 0;
        let mut min: c_int = 0;
        if unsafe { eglInitialize(self.handle, &mut maj, &mut min) } == 1 {
            Ok((maj, min))
        } else {
            Err(unsafe { eglGetError() })
        }
    }
    pub fn choose_config(&mut self, attribs: &[c_int]) -> Result<*mut c_void, i32> {
        let mut cfg: *mut c_void = core::ptr::null_mut();
        let mut n: c_int = 0;
        if unsafe {
            eglChooseConfig(
                self.handle,
                attribs.as_ptr(),
                &mut cfg as *mut *mut c_void as *mut c_void,
                1,
                &mut n,
            )
        } == 1
            && n > 0
        {
            Ok(cfg)
        } else {
            Err(unsafe { eglGetError() })
        }
    }
    pub fn create_window_surface(
        &mut self,
        config: *mut c_void,
        win: &za_sys::NativeWindow,
    ) -> Result<*mut c_void, i32> {
        let surf = unsafe {
            eglCreateWindowSurface(
                self.handle,
                config,
                win.as_raw() as *mut c_void,
                core::ptr::null(),
            )
        };
        if surf.is_null() {
            Err(unsafe { eglGetError() })
        } else {
            Ok(surf)
        }
    }
    pub fn create_context(
        &mut self,
        config: *mut c_void,
        version: i32,
    ) -> Result<*mut c_void, i32> {
        let attribs = [EGL_CONTEXT_CLIENT_VERSION, version, EGL_NONE];
        let ctx =
            unsafe { eglCreateContext(self.handle, config, EGL_NO_CONTEXT, attribs.as_ptr()) };
        if ctx.is_null() {
            Err(unsafe { eglGetError() })
        } else {
            Ok(ctx)
        }
    }
    pub fn make_current(&self, surf: *mut c_void, ctx: *mut c_void) -> Result<(), i32> {
        if unsafe { eglMakeCurrent(self.handle, surf, surf, ctx) } == 1 {
            Ok(())
        } else {
            Err(unsafe { eglGetError() })
        }
    }
    pub fn swap_buffers(&self, surf: *mut c_void) -> Result<(), i32> {
        if unsafe { eglSwapBuffers(self.handle, surf) } == 1 {
            Ok(())
        } else {
            Err(unsafe { eglGetError() })
        }
    }
    pub fn handle(&self) -> *mut c_void {
        self.handle
    }
}

// ==================== Shader ====================
pub struct Shader {
    handle: c_int,
    shader_type: c_int,
}

impl Shader {
    pub fn from_source(ty: c_int, source: &str) -> Result<Self, i32> {
        let handle = unsafe { glCreateShader(ty) };
        if handle == 0 {
            return Err(0x9999);
        }
        let src_ptr = source.as_bytes().as_ptr() as *const c_char;
        let len = source.len() as c_int;
        unsafe {
            glShaderSource(handle, 1, &src_ptr, &len);
        }
        unsafe {
            glCompileShader(handle);
        }
        let mut status: c_int = 0;
        unsafe {
            glGetShaderiv(handle, GL_COMPILE_STATUS, &mut status);
        }
        if status == 0 {
            unsafe {
                glDeleteShader(handle);
            }
            return Err(0x9998);
        }
        Ok(Self {
            handle,
            shader_type: ty,
        })
    }
    pub fn handle(&self) -> c_int {
        self.handle
    }
    pub fn shader_type(&self) -> c_int {
        self.shader_type
    }
}

impl Drop for Shader {
    fn drop(&mut self) {
        unsafe {
            glDeleteShader(self.handle);
        }
    }
}

// ==================== Shaders ====================
pub const WAVE_VERTEX_SHADER: &str = r#"
attribute vec2 a_pos;
attribute vec2 a_uv;
attribute vec4 a_color;
varying vec2 v_uv;
varying vec4 v_color;
uniform float u_time;
uniform float u_wave_amp;
uniform float u_wave_freq;
uniform mat4 u_matrix;

void main() {
    vec2 pos = a_pos;
    pos.y += sin(pos.x * u_wave_freq + u_time) * u_wave_amp;
    gl_Position = u_matrix * vec4(pos, 0.0, 1.0);
    v_uv = a_uv;
    v_color = a_color;
}
"#;

pub const WAVE_FRAGMENT_SHADER: &str = r#"
#extension GL_OES_standard_derivatives : enable
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 v_uv;
varying vec4 v_color;
uniform sampler2D u_texture;
uniform float u_px_range;
uniform float u_is_msdf; // 1.0 للنصوص، 0.0 للصور العادية

float median(float r, float g, float b) {
    return max(min(r, g), min(max(r, g), b));
}

void main() {
    vec4 tex_color = texture2D(u_texture, v_uv);
    
    if (u_is_msdf > 0.5) {
        // المعادلة القياسية الرسمية من msdfgen لحساب screenPxRange لكل حجم خط
        float sd = median(tex_color.r, tex_color.g, tex_color.b);
        float opacity;
#ifdef GL_OES_standard_derivatives
        vec2 unit_range = vec2(12.0) / vec2(1024.0, 1024.0);
        vec2 screen_tex_size = vec2(1.0) / max(fwidth(v_uv), vec2(0.00001));
        float screen_px_range = max(0.5 * dot(unit_range, screen_tex_size), 1.0);
        opacity = clamp(screen_px_range * (sd - 0.5) + 0.5, 0.0, 1.0);
#else
        float screen_px_dist = u_px_range * (sd - 0.5);
        opacity = clamp(screen_px_dist + 0.5, 0.0, 1.0);
#endif
        gl_FragColor = vec4(v_color.rgb, v_color.a * opacity);
    } else {
        // الوضع العادي (للألعاب)
        gl_FragColor = v_color * tex_color;
    }
}
"#;

// ==================== Program ====================
pub struct Program {
    handle: c_int,
}

impl Program {
    pub fn bind_attrib_location(&self, index: c_int, name: &str) {
        let mut name_buf = [0u8; 64];
        let len = name.len().min(63);
        name_buf[..len].copy_from_slice(&name.as_bytes()[..len]);
        unsafe {
            glBindAttribLocation(self.handle, index, name_buf.as_ptr() as *const c_char);
        }
    }
    pub fn new() -> Result<Self, i32> {
        let h = unsafe { glCreateProgram() };
        if h == 0 {
            Err(0x9997)
        } else {
            Ok(Self { handle: h })
        }
    }
    pub fn attach_shader(&self, shader: &Shader) {
        unsafe {
            glAttachShader(self.handle, shader.handle());
        }
    }
    pub fn link(&self) -> Result<(), i32> {
        unsafe {
            glLinkProgram(self.handle);
        }
        let mut status: c_int = 0;
        unsafe {
            glGetProgramiv(self.handle, GL_LINK_STATUS, &mut status);
        }
        if status == 0 {
            Err(0x9996)
        } else {
            Ok(())
        }
    }
    pub fn use_program(&self) {
        unsafe {
            glUseProgram(self.handle);
        }
    }
    pub fn uniform_location(&self, name: &str) -> c_int {
        let mut name_buf = [0u8; 64];
        let len = name.len().min(63);
        name_buf[..len].copy_from_slice(&name.as_bytes()[..len]);
        unsafe { glGetUniformLocation(self.handle, name_buf.as_ptr() as *const c_char) }
    }
    pub fn set_mat4(&self, loc: c_int, mat: &Mat4) {
        let arr = mat.to_array();
        unsafe {
            glUniformMatrix4fv(loc, 1, 0, arr.as_ptr());
        }
    }
    pub fn set_f32(&self, loc: c_int, v: f32) {
        unsafe {
            glUniform1f(loc, v);
        }
    }
      pub fn set_vec2(&self, loc: c_int, x: f32, y: f32) {
        unsafe {
            glUniform2f(loc, x, y);
        }
    }
    pub fn set_vec4(&self, loc: c_int, x: f32, y: f32, z: f32, w: f32) {
        unsafe {
            glUniform4f(loc, x, y, z, w);
        }
    }
    pub fn set_i32(&self, loc: c_int, v: i32) {
        unsafe {
            glUniform1i(loc, v);
        }
    }
    pub fn handle(&self) -> c_int {
        self.handle
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        unsafe {
            glDeleteProgram(self.handle);
        }
    }
}

// ==================== Buffer ====================
pub struct Buffer {
    handle: c_int,
    target: c_int,
}

impl Buffer {
    pub fn new(target: c_int) -> Result<Self, i32> {
        let mut h: c_int = 0;
        unsafe {
            glGenBuffers(1, &mut h);
        }
        if h == 0 {
            Err(0x9995)
        } else {
            Ok(Self { handle: h, target })
        }
    }
    pub fn bind(&self) {
        unsafe {
            glBindBuffer(self.target, self.handle);
        }
    }
    pub fn upload<T>(&self, data: &[T], usage: c_int) {
        self.bind();
        unsafe {
            glBufferData(
                self.target,
                (data.len() * core::mem::size_of::<T>()) as isize,
                data.as_ptr() as *const c_void,
                usage,
            );
        }
    }
    pub fn handle(&self) -> c_int {
        self.handle
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe {
            glDeleteBuffers(1, &self.handle);
        }
    }
}

// ==================== Texture ====================
pub struct Texture {
    handle: c_int,
}

impl Texture {
    pub fn new() -> Result<Self, i32> {
        let mut h: c_int = 0;
        unsafe {
            glGenTextures(1, &mut h);
        }
        if h == 0 {
            Err(0x9994)
        } else {
            Ok(Self { handle: h })
        }
    }
    pub fn bind(&self, unit: c_int) {
        unsafe {
            glActiveTexture(GL_TEXTURE0 + unit);
            glBindTexture(GL_TEXTURE_2D, self.handle);
        }
    }
    pub fn upload_rgba(&self, width: i32, height: i32, data: &[u8]) -> Result<(), &'static str> {
        let expected = (width * height * 4) as usize;
        if data.len() != expected {
            return Err("RGBA size mismatch");
        }
        self.bind(0);
        unsafe {
            glTexImage2D(
                GL_TEXTURE_2D,
                0,
                GL_RGBA as c_int,
                width,
                height,
                0,
                GL_RGBA,
                GL_UNSIGNED_BYTE,
                data.as_ptr() as *const c_void,
            );
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
        }
        Ok(())
    }
    pub fn handle(&self) -> c_int {
        self.handle
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        unsafe {
            glDeleteTextures(1, &self.handle);
        }
    }
}

// ==================== Vertex & BatchRenderer ====================
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub pos: Vec2,
    pub uv: Vec2,
    pub color: [u8; 4],
}

impl Vertex {
    pub fn new(pos: Vec2, uv: Vec2, color: Color) -> Self {
        Self {
            pos,
            uv,
            color: color.to_u8(),
        }
    }
}

pub struct BatchRenderer<const MAX_VERTICES: usize, const MAX_INDICES: usize> {
    vertices: [Vertex; MAX_VERTICES],
    indices: [u16; MAX_INDICES],
    vertex_count: usize,
    index_count: usize,
    vbo: Option<Buffer>,
    ibo: Option<Buffer>,
    program: Option<Program>,
    white_texture: Option<Texture>,
    current_texture: c_int,
    pub is_msdf: bool,
    pub px_range: f32, // ✅ الحقل الجديد
    u_matrix: c_int,
    u_time: c_int,
    u_wave_amp: c_int,
    u_wave_freq: c_int,
    u_px_range: c_int,
    u_is_msdf: c_int,
    u_texture: c_int,
}

impl<const MAX_VERTICES: usize, const MAX_INDICES: usize> BatchRenderer<MAX_VERTICES, MAX_INDICES> {
    pub fn new() -> Result<Self, i32> {
        if MAX_VERTICES == 0 || MAX_INDICES == 0 {
            return Err(0x9993);
        }

        let vs = Shader::from_source(GL_VERTEX_SHADER, WAVE_VERTEX_SHADER)?;
        let fs = Shader::from_source(GL_FRAGMENT_SHADER, WAVE_FRAGMENT_SHADER)?;
        let prog = Program::new()?;
        prog.bind_attrib_location(0, "a_pos");
        prog.bind_attrib_location(1, "a_uv");
        prog.bind_attrib_location(2, "a_color");
        prog.attach_shader(&vs);
        prog.attach_shader(&fs);
        prog.link()?;
        let u_matrix = prog.uniform_location("u_matrix");
        let u_time = prog.uniform_location("u_time");
        let u_wave_amp = prog.uniform_location("u_wave_amp");
        let u_wave_freq = prog.uniform_location("u_wave_freq");
        let u_px_range = prog.uniform_location("u_px_range");
        let u_is_msdf = prog.uniform_location("u_is_msdf");
        let u_texture = prog.uniform_location("u_texture");

        let white_tex = Texture::new()?;
        let white_pixel: [u8; 4] = [255, 255, 255, 255];
        white_tex
            .upload_rgba(1, 1, &white_pixel)
            .map_err(|_| 0x9992)?;
        let white_handle = white_tex.handle();

        let vbo = Buffer::new(GL_ARRAY_BUFFER)?;
        let ibo = Buffer::new(GL_ELEMENT_ARRAY_BUFFER)?;
        let mut indices = [0u16; MAX_INDICES];
        let max_quads = MAX_VERTICES / 4;
        for i in 0..max_quads {
            let base = (i * 4) as u16;
            let idx = i * 6;
            if idx + 5 >= MAX_INDICES {
                break;
            }
            indices[idx] = base;
            indices[idx + 1] = base + 1;
            indices[idx + 2] = base + 2;
            indices[idx + 3] = base;
            indices[idx + 4] = base + 2;
            indices[idx + 5] = base + 3;
        }
        ibo.upload(&indices, GL_STATIC_DRAW);

        Ok(Self {
            vertices: [Vertex::new(Vec2::ZERO, Vec2::ZERO, Color::TRANSPARENT); MAX_VERTICES],
            indices,
            vertex_count: 0,
            index_count: 0,
            vbo: Some(vbo),
            ibo: Some(ibo),
            program: Some(prog),
            white_texture: Some(white_tex),
            current_texture: white_handle,
            is_msdf: false,
            px_range: 8.0,
            u_matrix,
            u_time,
            u_wave_amp,
            u_wave_freq,
            u_px_range,
            u_is_msdf,
            u_texture,
        })
    }
    pub fn begin_frame(&mut self) {
        self.vertex_count = 0;
        self.index_count = 0;
        self.is_msdf = false; // ✅ الافتراضي دائماً: صور عادية
        self.px_range = 8.0;
        if let Some(ref white) = self.white_texture {
            self.current_texture = white.handle();
        }
    }
    pub fn draw_quad(&mut self, rect: Rect, uv: Rect, color: Color) {
        if self.vertex_count + 4 > MAX_VERTICES || self.index_count + 6 > MAX_INDICES {
            return;
        }
        let base = self.vertex_count;
        let c = color.to_u8();
        self.vertices[base] = Vertex {
            pos: Vec2::new(rect.min.x, rect.min.y),
            uv: Vec2::new(uv.min.x, uv.min.y),
            color: c,
        };
        self.vertices[base + 1] = Vertex {
            pos: Vec2::new(rect.max.x, rect.min.y),
            uv: Vec2::new(uv.max.x, uv.min.y),
            color: c,
        };
        self.vertices[base + 2] = Vertex {
            pos: Vec2::new(rect.max.x, rect.max.y),
            uv: Vec2::new(uv.max.x, uv.max.y),
            color: c,
        };
        self.vertices[base + 3] = Vertex {
            pos: Vec2::new(rect.min.x, rect.max.y),
            uv: Vec2::new(uv.min.x, uv.max.y),
            color: c,
        };
        self.vertex_count += 4;
        self.index_count += 6;
    }
    pub fn set_texture(&mut self, texture: &Texture) {
        self.current_texture = texture.handle();
    }
    pub fn end_frame(&mut self, matrix: &Mat4, time: f32, wave_amp: f32, wave_freq: f32) {
        if self.vertex_count == 0 {
            return;
        }
        if let Some(ref vbo) = self.vbo {
            vbo.upload(&self.vertices[..self.vertex_count], GL_DYNAMIC_DRAW);
        }
        if let Some(ref prog) = self.program {
            unsafe {
                prog.use_program();
                prog.set_mat4(self.u_matrix, matrix);
                prog.set_f32(self.u_time, time);
                prog.set_f32(self.u_wave_amp, wave_amp);
                prog.set_f32(self.u_wave_freq, wave_freq);
                prog.set_f32(self.u_px_range, self.px_range);
                prog.set_f32(self.u_is_msdf, if self.is_msdf { 1.0 } else { 0.0 });
                prog.set_i32(self.u_texture, 0);
                glActiveTexture(GL_TEXTURE0);
                glBindTexture(GL_TEXTURE_2D, self.current_texture);
            }
            unsafe {
                glEnableVertexAttribArray(0);
                glEnableVertexAttribArray(1);
                glEnableVertexAttribArray(2);
                glVertexAttribPointer(0, 2, GL_FLOAT, 0, 20, core::ptr::null());
                glVertexAttribPointer(1, 2, GL_FLOAT, 0, 20, 8 as *const c_void);
                glVertexAttribPointer(2, 4, GL_UNSIGNED_BYTE, 1, 20, 16 as *const c_void);
                if let Some(ref ibo) = self.ibo {
                    ibo.bind();
                }
                glDrawElements(
                    GL_TRIANGLES,
                    self.index_count as c_int,
                    GL_UNSIGNED_SHORT,
                    core::ptr::null(),
                );
                glDisableVertexAttribArray(0);
                glDisableVertexAttribArray(1);
                glDisableVertexAttribArray(2);
            }
        }
    }
    pub fn vertex_count(&self) -> usize {
        self.vertex_count
    }
    pub fn index_count(&self) -> usize {
        self.index_count
    }
}

// ==================== EGL Fallback ====================
impl EglDisplay {
    pub fn choose_config_with_fallback(&mut self) -> Result<*mut c_void, i32> {
        let configs: &[&[c_int]] = &[
            &[
                EGL_SURFACE_TYPE,
                EGL_WINDOW_BIT,
                EGL_RENDERABLE_TYPE,
                EGL_OPENGL_ES2_BIT,
                EGL_RED_SIZE,
                8,
                EGL_GREEN_SIZE,
                8,
                EGL_BLUE_SIZE,
                8,
                EGL_ALPHA_SIZE,
                8,
                EGL_DEPTH_SIZE,
                16,
                EGL_STENCIL_SIZE,
                8,
                EGL_NONE,
            ],
            &[
                EGL_SURFACE_TYPE,
                EGL_WINDOW_BIT,
                EGL_RENDERABLE_TYPE,
                EGL_OPENGL_ES2_BIT,
                EGL_RED_SIZE,
                8,
                EGL_GREEN_SIZE,
                8,
                EGL_BLUE_SIZE,
                8,
                EGL_ALPHA_SIZE,
                8,
                EGL_DEPTH_SIZE,
                16,
                EGL_NONE,
            ],
            &[
                EGL_SURFACE_TYPE,
                EGL_WINDOW_BIT,
                EGL_RENDERABLE_TYPE,
                EGL_OPENGL_ES2_BIT,
                EGL_RED_SIZE,
                8,
                EGL_GREEN_SIZE,
                8,
                EGL_BLUE_SIZE,
                8,
                EGL_ALPHA_SIZE,
                8,
                EGL_NONE,
            ],
            &[
                EGL_SURFACE_TYPE,
                EGL_WINDOW_BIT,
                EGL_RENDERABLE_TYPE,
                EGL_OPENGL_ES3_BIT,
                EGL_RED_SIZE,
                8,
                EGL_GREEN_SIZE,
                8,
                EGL_BLUE_SIZE,
                8,
                EGL_ALPHA_SIZE,
                8,
                EGL_NONE,
            ],
            &[
                EGL_SURFACE_TYPE,
                EGL_WINDOW_BIT,
                EGL_RENDERABLE_TYPE,
                EGL_OPENGL_ES2_BIT,
                EGL_NONE,
            ],
        ];

        for (i, attribs) in configs.iter().enumerate() {
            match self.choose_config(attribs) {
                Ok(cfg) => {
                    match i {
                        0 => za_sys::android_log(
                            za_sys::LogLevel::Info,
                            "za-GLES",
                            "Config1: RGBA8+Depth+Stencil",
                        ),
                        1 => za_sys::android_log(
                            za_sys::LogLevel::Info,
                            "za-GLES",
                            "Config2: RGBA8+Depth",
                        ),
                        2 => za_sys::android_log(
                            za_sys::LogLevel::Info,
                            "za-GLES",
                            "Config3: RGBA8 only",
                        ),
                        3 => za_sys::android_log(
                            za_sys::LogLevel::Info,
                            "za-GLES",
                            "Config4: ES3 fallback",
                        ),
                        4 => za_sys::android_log(
                            za_sys::LogLevel::Info,
                            "za-GLES",
                            "Config5: Minimal",
                        ),
                        _ => {}
                    }
                    return Ok(cfg);
                }
                Err(_) => continue,
            }
        }
        Err(0x3001)
    }
}

// ==================== GL Context ====================
pub struct GlContext {
    display: EglDisplay,
    surface: *mut c_void,
    context: *mut c_void,
    width: i32,
    height: i32,
    window: za_sys::NativeWindow,
}

impl GlContext {
    pub fn setup_gl_state(&self) {
        unsafe {
            glClearColor(0.0, 0.0, 0.0, 1.0);
            glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
        }
    }

    pub fn from_window(win: za_sys::NativeWindow) -> Result<Self, i32> {
        let w = win.width();
        let h = win.height();

        let mut dpy = EglDisplay::get_default().map_err(|e| {
            za_sys::android_log(za_sys::LogLevel::Error, "za-GLES", "eglGetDisplay failed");
            e
        })?;

        let (_maj, _min) = dpy.initialize().map_err(|e| {
            za_sys::android_log(za_sys::LogLevel::Error, "za-GLES", "eglInitialize failed");
            e
        })?;

        let cfg = dpy.choose_config_with_fallback().map_err(|e| {
            za_sys::android_log(za_sys::LogLevel::Error, "za-GLES", "eglChooseConfig failed");
            e
        })?;

        dpy.config = cfg;

        let surf = dpy.create_window_surface(cfg, &win).map_err(|e| {
            za_sys::android_log(
                za_sys::LogLevel::Error,
                "za-GLES",
                "eglCreateWindowSurface failed",
            );
            e
        })?;

        let ctx = dpy.create_context(cfg, 2).map_err(|e| {
            za_sys::android_log(
                za_sys::LogLevel::Error,
                "za-GLES",
                "eglCreateContext failed",
            );
            e
        })?;

        Ok(Self {
            display: dpy,
            surface: surf,
            context: ctx,
            width: w,
            height: h,
            window: win,
        })
    }

    pub fn update_surface(&mut self, new_win: za_sys::NativeWindow) -> Result<(), i32> {
        unsafe {
            let _ = self.display.make_current(EGL_NO_SURFACE, EGL_NO_CONTEXT);
            if !self.surface.is_null() {
                eglDestroySurface(self.display.handle(), self.surface);
            }
            let new_surf = eglCreateWindowSurface(
                self.display.handle(),
                self.display.config,
                new_win.as_raw() as *mut c_void,
                core::ptr::null(),
            );
            if new_surf.is_null() {
                return Err(eglGetError());
            }
            self.surface = new_surf;
            self.width = new_win.width();
            self.height = new_win.height();
            self.window = new_win;
        }
        Ok(())
    }

    pub fn make_current(&self) -> Result<(), i32> {
        self.display.make_current(self.surface, self.context)
    }

    pub fn swap_buffers(&self) -> Result<(), i32> {
        self.display.swap_buffers(self.surface)
    }

    pub fn clear(&self) {
        unsafe {
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
        }
    }

    pub fn update_viewport(&self, w: i32, h: i32) {
        unsafe {
            glViewport(0, 0, w, h);
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }
    pub fn height(&self) -> i32 {
        self.height
    }
}

impl Drop for GlContext {
    fn drop(&mut self) {
        unsafe {
            let _ = self.display.make_current(EGL_NO_SURFACE, EGL_NO_CONTEXT);
            if !self.surface.is_null() {
                eglDestroySurface(self.display.handle(), self.surface);
            }
            if !self.context.is_null() {
                eglDestroyContext(self.display.handle(), self.context);
            }
        }
    }
}
// ==================== ZAVOGLES v2 Backdrop (Frost Gray / OLED Black + Wave + Particles) ====================

pub const BACKDROP_VERTEX_SHADER: &str = r#"
attribute vec2 a_pos;
varying vec2 v_uv;

void main() {
    v_uv = a_pos * 0.5 + 0.5;
    gl_Position = vec4(a_pos, 0.0, 1.0);
}
"#;

pub const BACKDROP_FRAGMENT_SHADER: &str = r#"
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

varying vec2 v_uv;
uniform float u_time;
uniform float u_aspect;
uniform float u_theme;            // 0.0 = Frost Gray, 1.0 = Pure Black (OLED)
uniform float u_wave_amp;         // 0.0 .. 1.6 (default 1.0)
uniform float u_particle_density; // 0.0 .. 1.0 (default 0.7)
uniform float u_shake;            // 0.0 = calm, >0.0 = shake burst

float hash21(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

mat2 rot2d(float a) {
    float s = sin(a);
    float c = cos(a);
    return mat2(c, -s, s, c);
}

float ribbon(vec2 uv, float base_y, float freq, float speed, float phase, float thickness, float amp) {
    float wave =
        sin(uv.x * 3.14159 * freq + u_time * speed + phase) * 0.036 * amp +
        cos(uv.x * 3.14159 * (freq * 0.65) - u_time * (speed * 0.6) + phase) * 0.018 * amp;

    float d = abs(uv.y - (base_y + wave));
    float taper = sin(clamp(uv.x, 0.0, 1.0) * 3.14159);
    float w = thickness * (0.35 + 0.65 * taper);
    return 1.0 - smoothstep(w * 0.25, w, d);
}

float particle_layer(vec2 uv, float aspect, float scale, float speed, float density, float shake, float angle) {
    vec2 p = rot2d(angle) * vec2(uv.x * aspect, uv.y) * scale;
    p.y -= u_time * speed;
    p.x += sin(u_time * 0.28 + p.y * 0.35) * 0.12;

    vec2 id = floor(p);
    vec2 gv = fract(p) - 0.5;

    float h = hash21(id);
    if (h > density) {
        return 0.0;
    }

    vec2 offset = (vec2(hash21(id + 1.7), hash21(id + 5.3)) - 0.5) * 0.82;
    offset.x += sin(u_time * 2.8 + h * 19.0) * 0.06 * shake;
    offset.y += cos(u_time * 2.4 + h * 13.0) * 0.06 * shake;

    float dist = length(gv - offset);
    float size = mix(0.025, 0.072, fract(h * 17.3)) * (1.0 + shake * 0.22);
    float twinkle = 0.50 + 0.50 * sin(u_time * 1.9 + h * 25.0);
    return (1.0 - smoothstep(size * 0.18, size, dist)) * twinkle;
}

void main() {
    // Flip Y so uv.y = 0.0 is bottom, 1.0 is top
    vec2 uv = v_uv;

    // Theme palettes: Frost Gray (0.0) vs Pure Black (1.0)
    vec3 frost_a = vec3(0.067, 0.075, 0.094); // #111318
    vec3 frost_b = vec3(0.149, 0.165, 0.200); // #262a33
    vec3 oled_a  = vec3(0.000, 0.000, 0.000);
    vec3 oled_b  = vec3(0.035, 0.039, 0.050);

    vec3 bg_a = mix(frost_a, oled_a, u_theme);
    vec3 bg_b = mix(frost_b, oled_b, u_theme);

    vec3 col = mix(bg_a, bg_b, clamp(uv.y * 0.85 + (1.0 - uv.x) * 0.25, 0.0, 1.0));

    // Subtle PS5 top-left warm ambient glow (stronger on Frost Gray, softer on OLED)
    vec2 glow_uv = vec2((uv.x - 0.14) * u_aspect, uv.y - 0.96);
    float glow = exp(-dot(glow_uv, glow_uv) * 2.4) * mix(0.13, 0.05, u_theme);
    col += vec3(1.0, 0.91, 0.83) * glow;

    // 3 XMB-inspired layered silk ribbons
    if (u_wave_amp > 0.01) {
        float r1 = ribbon(uv, 0.36, 1.7, 0.55, 0.0, 0.085 * u_wave_amp, u_wave_amp);
        float r2 = ribbon(uv, 0.31, 2.2, 0.42, 1.6, 0.060 * u_wave_amp, u_wave_amp);
        float r3 = ribbon(uv, 0.41, 1.4, 0.35, 3.1, 0.045 * u_wave_amp, u_wave_amp);

        vec3 wave_col = mix(vec3(0.88, 0.91, 0.96), vec3(0.75, 0.79, 0.86), u_theme);
        float wave_strength = mix(0.11, 0.075, u_theme);
        col += wave_col * (r1 * wave_strength + r2 * wave_strength * 0.72 + r3 * wave_strength * 0.52);
    }

    // Three procedural floating particle layers
        if (u_particle_density > 0.01) {
        float p1 = particle_layer(uv, u_aspect, 5.2, 0.045, u_particle_density * 0.42, u_shake, 0.22);
        float p2 = particle_layer(uv + vec2(0.37, 0.19), u_aspect, 8.7, 0.070, u_particle_density * 0.35, u_shake, -0.64);
        float p3 = particle_layer(uv + vec2(0.13, 0.61), u_aspect, 12.5, 0.095, u_particle_density * 0.26, u_shake, 1.08);
        float p_alpha = mix(0.46, 0.34, u_theme);
        col += vec3(0.95, 0.97, 1.0) * (p1 * p_alpha + p2 * p_alpha * 0.68 + p3 * p_alpha * 0.42);
    }

    gl_FragColor = vec4(col, 1.0);
}
"#;

#[derive(Debug, Clone, Copy)]
pub struct BackdropParams {
    /// 0.0 = PS5 Frost Gray, 1.0 = Pure Black (OLED)
    pub theme: f32,
    /// Wave height multiplier (0.0 disables wave, 1.0 default)
    pub wave_amp: f32,
    /// Particle density (0.0 disables particles, 0.7 default)
    pub particle_density: f32,
    /// Shake burst energy (0.0 calm, decays smoothly after shake)
    pub shake: f32,
}

impl BackdropParams {
    pub const fn frost_gray() -> Self {
        Self {
            theme: 0.0,
            wave_amp: 1.0,
            particle_density: 0.7,
            shake: 0.0,
        }
    }

    pub const fn oled_black() -> Self {
        Self {
            theme: 1.0,
            wave_amp: 1.0,
            particle_density: 0.7,
            shake: 0.0,
        }
    }
}

pub struct BackdropRenderer {
    program: Program,
    vbo: Buffer,
    ibo: Buffer,
    u_time: c_int,
    u_aspect: c_int,
    u_theme: c_int,
    u_wave_amp: c_int,
    u_particle_density: c_int,
    u_shake: c_int,
}

impl BackdropRenderer {
    pub fn new() -> Result<Self, i32> {
        let vs = Shader::from_source(GL_VERTEX_SHADER, BACKDROP_VERTEX_SHADER)?;
        let fs = Shader::from_source(GL_FRAGMENT_SHADER, BACKDROP_FRAGMENT_SHADER)?;
        let program = Program::new()?;
        program.bind_attrib_location(0, "a_pos");
        program.attach_shader(&vs);
        program.attach_shader(&fs);
        program.link()?;

        let u_time = program.uniform_location("u_time");
        let u_aspect = program.uniform_location("u_aspect");
        let u_theme = program.uniform_location("u_theme");
        let u_wave_amp = program.uniform_location("u_wave_amp");
        let u_particle_density = program.uniform_location("u_particle_density");
        let u_shake = program.uniform_location("u_shake");

        // Full-screen clip-space quad (2D positions only)
        let verts: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, 1.0];
        let indices: [u16; 6] = [0, 1, 2, 0, 2, 3];

        let vbo = Buffer::new(GL_ARRAY_BUFFER)?;
        vbo.upload(&verts, GL_STATIC_DRAW);

        let ibo = Buffer::new(GL_ELEMENT_ARRAY_BUFFER)?;
        ibo.upload(&indices, GL_STATIC_DRAW);

        Ok(Self {
            program,
            vbo,
            ibo,
            u_time,
            u_aspect,
            u_theme,
            u_wave_amp,
            u_particle_density,
            u_shake,
        })
    }

    pub fn draw(&self, width: f32, height: f32, time: f32, params: &BackdropParams) {
        let aspect = if height > 0.0 { width / height } else { 1.0 };

        self.program.use_program();
        self.program.set_f32(self.u_time, time);
        self.program.set_f32(self.u_aspect, aspect);
        self.program.set_f32(self.u_theme, params.theme.clamp(0.0, 1.0));
        self.program.set_f32(self.u_wave_amp, params.wave_amp.max(0.0));
        self.program
            .set_f32(self.u_particle_density, params.particle_density.clamp(0.0, 1.0));
        self.program.set_f32(self.u_shake, params.shake.max(0.0));

        self.vbo.bind();
        self.ibo.bind();
        unsafe {
            glEnableVertexAttribArray(0);
            glVertexAttribPointer(0, 2, GL_FLOAT, 0, 8, core::ptr::null());
            glDrawElements(GL_TRIANGLES, 6, GL_UNSIGNED_SHORT, core::ptr::null());
            glDisableVertexAttribArray(0);
        }
    }
}
  // ==================== ZAVOGLES v2 SDF Rounded Rectangles ====================

pub const ROUNDED_VERTEX_SHADER: &str = r#"
attribute vec2 a_pos;
varying vec2 v_local;
uniform mat4 u_matrix;
uniform vec2 u_origin;
uniform vec2 u_size;

void main() {
    v_local = a_pos * u_size;
    vec2 world = u_origin + v_local;
    gl_Position = u_matrix * vec4(world, 0.0, 1.0);
}
"#;

pub const ROUNDED_FRAGMENT_SHADER: &str = r#"
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

varying vec2 v_local;
uniform vec2 u_size;
uniform float u_radius;
uniform vec4 u_fill;
uniform float u_border_w;
uniform vec4 u_border_col;

float sd_round_box(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + vec2(r);
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

void main() {
    vec2 half_size = u_size * 0.5;
    vec2 p = v_local - half_size;
    float r = clamp(u_radius, 0.0, min(half_size.x, half_size.y));

    float d = sd_round_box(p, half_size, r);

    // Anti-aliased outer edge (~1.4px soft feather)
    float outer_alpha = 1.0 - smoothstep(-0.7, 0.7, d);

    // Anti-aliased inner border
    float border_mask = 0.0;
    if (u_border_w > 0.01) {
        border_mask = smoothstep(-u_border_w - 0.7, -u_border_w + 0.7, d);
    }

    vec4 col = mix(u_fill, u_border_col, border_mask);
    gl_FragColor = vec4(col.rgb, col.a * outer_alpha);
}
"#;

pub struct RoundedRenderer {
    program: Program,
    vbo: Buffer,
    ibo: Buffer,
    u_matrix: c_int,
    u_origin: c_int,
    u_size: c_int,
    u_radius: c_int,
    u_fill: c_int,
    u_border_w: c_int,
    u_border_col: c_int,
}

impl RoundedRenderer {
    pub fn new() -> Result<Self, i32> {
        let vs = Shader::from_source(GL_VERTEX_SHADER, ROUNDED_VERTEX_SHADER)?;
        let fs = Shader::from_source(GL_FRAGMENT_SHADER, ROUNDED_FRAGMENT_SHADER)?;
        let program = Program::new()?;
        program.bind_attrib_location(0, "a_pos");
        program.attach_shader(&vs);
        program.attach_shader(&fs);
        program.link()?;

        let u_matrix = program.uniform_location("u_matrix");
        let u_origin = program.uniform_location("u_origin");
        let u_size = program.uniform_location("u_size");
        let u_radius = program.uniform_location("u_radius");
        let u_fill = program.uniform_location("u_fill");
        let u_border_w = program.uniform_location("u_border_w");
        let u_border_col = program.uniform_location("u_border_col");

        // Unit quad (0..1)
        let verts: [f32; 8] = [0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0];
        let indices: [u16; 6] = [0, 1, 2, 0, 2, 3];

        let vbo = Buffer::new(GL_ARRAY_BUFFER)?;
        vbo.upload(&verts, GL_STATIC_DRAW);

        let ibo = Buffer::new(GL_ELEMENT_ARRAY_BUFFER)?;
        ibo.upload(&indices, GL_STATIC_DRAW);

        Ok(Self {
            program,
            vbo,
            ibo,
            u_matrix,
            u_origin,
            u_size,
            u_radius,
            u_fill,
            u_border_w,
            u_border_col,
        })
    }

    pub fn draw_rect(
        &self,
        matrix: &Mat4,
        rect: Rect,
        radius: f32,
        fill: Color,
        border_width: f32,
        border_color: Color,
    ) {
        let w = rect.max.x - rect.min.x;
        let h = rect.max.y - rect.min.y;
        if w <= 0.0 || h <= 0.0 {
            return;
        }

        self.program.use_program();
        self.program.set_mat4(self.u_matrix, matrix);
        self.program.set_vec2(self.u_origin, rect.min.x, rect.min.y);
        self.program.set_vec2(self.u_size, w, h);
        self.program.set_f32(self.u_radius, radius);
        self.program.set_vec4(self.u_fill, fill.r, fill.g, fill.b, fill.a);
        self.program.set_f32(self.u_border_w, border_width);
        self.program.set_vec4(
            self.u_border_col,
            border_color.r,
            border_color.g,
            border_color.b,
            border_color.a,
        );

        self.vbo.bind();
        self.ibo.bind();
        unsafe {
            glEnableVertexAttribArray(0);
            glVertexAttribPointer(0, 2, GL_FLOAT, 0, 8, core::ptr::null());
            glDrawElements(GL_TRIANGLES, 6, GL_UNSIGNED_SHORT, core::ptr::null());
            glDisableVertexAttribArray(0);
        }
    }
}
