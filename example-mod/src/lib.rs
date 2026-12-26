//! Example NexusLoad plugin: greet on world entry and award two sticks when wood is broken.
use mc_api::{Host, ABI, EVENT_BREAK};

const WOOD: u8 = 5;
const STICK: u8 = 16;

#[no_mangle]
pub extern "C" fn nexus_abi() -> u32 {
    ABI
}

/// # Safety
/// MRE provides a valid Host pointer for the duration of this callback.
#[no_mangle]
pub unsafe extern "C" fn nexus_init(host: *const Host) {
    if let Some(host) = unsafe { host.as_ref() } {
        host.show("NEXUSLOAD: EXAMPLE MOD LOADED");
    }
}

/// # Safety
/// MRE provides a valid Host pointer for the duration of this callback.
#[no_mangle]
pub unsafe extern "C" fn nexus_event(
    host: *const Host,
    kind: u32,
    _x: i32,
    _y: i32,
    _z: i32,
    block: u8,
) {
    if let (Some(host), EVENT_BREAK, WOOD) = (unsafe { host.as_ref() }, kind, block) {
        (host.give)(host.ctx, STICK, 2);
        host.show("BONUS: 2 STICKS");
    }
}
