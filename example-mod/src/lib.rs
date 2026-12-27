//! Example NexusLoad plugin showing the safe API facade.
use mc_api::{BlockEvent, EventKind, Host, ABI};

const WOOD_BLOCK: u8 = 5;
const STICK_ITEM: u8 = 16;

#[no_mangle]
pub extern "C" fn nexus_abi() -> u32 {
    ABI
}

/// # Safety
/// MRE provides a valid Host pointer for the duration of this callback.
/// The pointer must not be stored or used from another thread.
#[no_mangle]
pub unsafe extern "C" fn nexus_init(host: *const Host) {
    let Some(host) = (unsafe { host.as_ref() }) else {
        return;
    };

    let api = host.api();
    let position = api.player().position();
    api.message(&format!(
        "NexusLoad example ready | player: {:.1}, {:.1}, {:.1}",
        position.x, position.y, position.z
    ));
}

/// # Safety
/// MRE provides a valid Host pointer for the duration of this callback.
#[no_mangle]
pub unsafe extern "C" fn nexus_tick(host: *const Host, _dt: f32) {
    let Some(host) = (unsafe { host.as_ref() }) else {
        return;
    };

    // Demonstrate a world query through the high-level API.
    let api = host.api();
    let player = api.player().position();
    let feet = mc_api::BlockPos::new(
        player.x.floor() as i32,
        player.y.floor() as i32,
        player.z.floor() as i32,
    );
    let _block_below_player = api.world().get_block_id(feet);
}

/// # Safety
/// MRE provides a valid Host pointer for the duration of this callback.
#[no_mangle]
pub unsafe extern "C" fn nexus_event(
    host: *const Host,
    kind: u32,
    x: i32,
    y: i32,
    z: i32,
    block_id: u8,
) {
    let (Some(host), Some(event)) = (
        unsafe { host.as_ref() },
        BlockEvent::from_raw(kind, x, y, z, block_id),
    ) else {
        return;
    };

    if event.kind == EventKind::BlockBreak && event.block_id == WOOD_BLOCK {
        let api = host.api();
        api.inventory().give(STICK_ITEM, 2);
        api.message("Example mod: +2 sticks");
    }
}
