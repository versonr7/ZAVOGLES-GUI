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
