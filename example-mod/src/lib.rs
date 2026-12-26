//! Пример мода: приветствие и бонусные палки за срубленное дерево.
use mc_modapi::{Host, ABI, EVENT_BREAK};

const WOOD: u8 = 5;
const STICK: u8 = 16;

#[no_mangle]
pub extern "C" fn nexus_abi() -> u32 {
    ABI
}

/// # Safety
/// `host` действителен на время вызова.
#[no_mangle]
pub unsafe extern "C" fn nexus_init(host: *const Host) {
    if let Some(host) = host.as_ref() {
        host.show("NEXUSLOAD: EXAMPLE MOD LOADED");
    }
}

/// # Safety
/// `host` действителен на время вызова.
#[no_mangle]
pub unsafe extern "C" fn nexus_event(host: *const Host, kind: u32, _x: i32, _y: i32, _z: i32, block: u8) {
    if let (Some(host), EVENT_BREAK, WOOD) = (host.as_ref(), kind, block) {
        (host.give)(host.ctx, STICK, 2);
        host.show("BONUS: 2 STICKS");
    }
}
