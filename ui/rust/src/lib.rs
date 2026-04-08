pub mod api;
pub mod audio;
pub mod executor;
pub mod intent;
pub mod stt;
mod frb_generated;

#[cfg(target_os = "macos")]
#[link(name = "c++")]
#[link(name = "Accelerate", kind = "framework")]
extern "C" {}
