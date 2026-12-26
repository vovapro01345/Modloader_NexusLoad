//! Shared C ABI between NexusLoad plugins and Minecraft Rust Edition 0.13.
use std::ffi::c_void;

/// Increment this when the layout or meaning of the ABI changes.
pub const ABI: u32 = 2;

pub const EVENT_BREAK: u32 = 1;
pub const EVENT_PLACE: u32 = 2;

/// Game functions. The pointer is valid only for the duration of a callback.
#[repr(C)]
pub struct Host {
    pub ctx: *mut c_void,
    pub get_block: extern "C" fn(*mut c_void, i32, i32, i32) -> i32,
    pub set_block: extern "C" fn(*mut c_void, i32, i32, i32, u8),
    pub give: extern "C" fn(*mut c_void, u8, u32),
    pub player_pos: extern "C" fn(*mut c_void, *mut [f32; 3]),
    /// Displays a UTF-8 notice. The bytes are read only during this call.
    pub message: extern "C" fn(*mut c_void, *const u8, usize),
}

impl Host {
    /// Ask MRE to display a short on-screen message.
    pub fn show(&self, text: &str) {
        (self.message)(self.ctx, text.as_ptr(), text.len());
    }
}

/// Writes a line into the supplied buffer and returns its byte length.
pub type TextFn = extern "C" fn(*mut c_void, usize, *mut u8, usize) -> usize;

/// Extension callbacks registered with MRE before `mre_main` is called.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extension {
    pub abi: u32,
    pub user: *mut c_void,
    /// Main-menu button label.
    pub button: TextFn,
    /// Text lines shown on the extension's menu page.
    pub line: TextFn,
    pub click: extern "C" fn(*mut c_void, usize),
    pub tick: extern "C" fn(*mut c_void, *const Host, f32),
    pub event: extern "C" fn(*mut c_void, *const Host, u32, i32, i32, i32, u8),
}
