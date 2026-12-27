//! Shared C ABI and safe convenience API for NexusLoad plugins.
//!
//! ABI 2 is intentionally kept layout-compatible with Minecraft Rust Edition
//! 0.13. The high-level wrappers below only call functions already supplied by
//! the game; adding new engine capabilities requires a coordinated game-side
//! ABI update.

use std::ffi::c_void;

/// Increment only when the C-compatible structure layout or callback meaning changes.
pub const ABI: u32 = 2;

pub const EVENT_BREAK: u32 = 1;
pub const EVENT_PLACE: u32 = 2;

pub type BlockId = u8;
pub type ItemId = u8;

/// Integer block coordinates in the world.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl BlockPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
}

/// World-space player position.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub const fn as_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

/// Block events currently emitted by the MRE 0.13 extension bridge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    BlockBreak,
    BlockPlace,
}

impl EventKind {
    pub const fn from_raw(value: u32) -> Option<Self> {
        match value {
            EVENT_BREAK => Some(Self::BlockBreak),
            EVENT_PLACE => Some(Self::BlockPlace),
            _ => None,
        }
    }

    pub const fn as_raw(self) -> u32 {
        match self {
            Self::BlockBreak => EVENT_BREAK,
            Self::BlockPlace => EVENT_PLACE,
        }
    }
}

/// Typed view of the raw block-event arguments passed by the loader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockEvent {
    pub kind: EventKind,
    pub position: BlockPos,
    pub block_id: BlockId,
}

impl BlockEvent {
    pub const fn from_raw(
        kind: u32,
        x: i32,
        y: i32,
        z: i32,
        block_id: BlockId,
    ) -> Option<Self> {
        match EventKind::from_raw(kind) {
            Some(kind) => Some(Self {
                kind,
                position: BlockPos::new(x, y, z),
                block_id,
            }),
            None => None,
        }
    }
}

/// Game functions. The pointer is valid only for the duration of a callback.
///
/// Do not store this pointer, copy it into a global, or call it from another
/// thread. The function table is supplied by the MRE game library.
#[repr(C)]
pub struct Host {
    pub ctx: *mut c_void,
    pub get_block: extern "C" fn(*mut c_void, i32, i32, i32) -> i32,
    pub set_block: extern "C" fn(*mut c_void, i32, i32, i32, BlockId),
    pub give: extern "C" fn(*mut c_void, ItemId, u32),
    pub player_pos: extern "C" fn(*mut c_void, *mut [f32; 3]),
    /// Displays UTF-8 bytes. The game reads the bytes only during this call.
    pub message: extern "C" fn(*mut c_void, *const u8, usize),
}

impl Host {
    /// Build a short-lived, safe-to-call wrapper around the current game host.
    pub fn api(&self) -> GameApi<'_> {
        GameApi { host: self }
    }

    /// Compatibility helper retained for existing plugins.
    pub fn show(&self, text: &str) {
        self.api().message(text);
    }
}

/// High-level game API available during a plugin callback.
///
/// This wrapper cannot outlive the borrowed `Host`. It is deliberately
/// `!Send`/`!Sync` through the host reference and should be used on the game
/// thread only.
pub struct GameApi<'a> {
    host: &'a Host,
}

impl<'a> GameApi<'a> {
    pub fn world(&self) -> WorldApi<'a> {
        WorldApi { host: self.host }
    }

    pub fn player(&self) -> PlayerApi<'a> {
        PlayerApi { host: self.host }
    }

    pub fn inventory(&self) -> InventoryApi<'a> {
        InventoryApi { host: self.host }
    }

    /// Display a UTF-8 message in the game.
    pub fn message(&self, text: &str) {
        (self.host.message)(self.host.ctx, text.as_ptr(), text.len());
    }
}

#[derive(Clone, Copy)]
pub struct WorldApi<'a> {
    host: &'a Host,
}

impl WorldApi<'_> {
    /// Return the game's raw block ID at this position.
    ///
    /// The current game callback returns `i32`; its sentinel values are
    /// preserved instead of being guessed or silently converted.
    pub fn get_block_id(&self, position: BlockPos) -> i32 {
        (self.host.get_block)(
            self.host.ctx,
            position.x,
            position.y,
            position.z,
        )
    }

    /// Set a block using the block IDs understood by the game build.
    pub fn set_block(&self, position: BlockPos, block_id: BlockId) {
        (self.host.set_block)(
            self.host.ctx,
            position.x,
            position.y,
            position.z,
            block_id,
        );
    }
}

#[derive(Clone, Copy)]
pub struct PlayerApi<'a> {
    host: &'a Host,
}

impl PlayerApi<'_> {
    /// Read the player's current world position.
    pub fn position(&self) -> Vec3 {
        let mut position = [0.0_f32; 3];
        (self.host.player_pos)(self.host.ctx, &mut position);
        Vec3::new(position[0], position[1], position[2])
    }
}

#[derive(Clone, Copy)]
pub struct InventoryApi<'a> {
    host: &'a Host,
}

impl InventoryApi<'_> {
    /// Give an item using the numeric item ID understood by the game build.
    pub fn give(&self, item_id: ItemId, count: u32) {
        if count != 0 {
            (self.host.give)(self.host.ctx, item_id, count);
        }
    }
}

/// Writes a line into the supplied buffer and returns its UTF-8 byte length.
pub type TextFn = extern "C" fn(*mut c_void, usize, *mut u8, usize) -> usize;

/// Extension callbacks registered with MRE before `mre_main` is called.
///
/// Keep this layout synchronized with the game's extension structure. The
/// current loader/game contract is ABI 2.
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
    pub event: extern "C" fn(*mut c_void, *const Host, u32, i32, i32, i32, BlockId),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct MockGame {
        block_id: i32,
        last_set: Option<(BlockPos, BlockId)>,
        given: Option<(ItemId, u32)>,
        position: [f32; 3],
        message: String,
    }

    unsafe fn state(ctx: *mut c_void) -> &'static mut MockGame {
        // Test-only host context, valid for the duration of each test.
        unsafe { &mut *ctx.cast::<MockGame>() }
    }

    extern "C" fn get_block(ctx: *mut c_void, _x: i32, _y: i32, _z: i32) -> i32 {
        unsafe { state(ctx).block_id }
    }

    extern "C" fn set_block(ctx: *mut c_void, x: i32, y: i32, z: i32, id: BlockId) {
        unsafe { state(ctx).last_set = Some((BlockPos::new(x, y, z), id)); }
    }

    extern "C" fn give(ctx: *mut c_void, id: ItemId, count: u32) {
        unsafe { state(ctx).given = Some((id, count)); }
    }

    extern "C" fn player_pos(ctx: *mut c_void, out: *mut [f32; 3]) {
        if let Some(out) = unsafe { out.as_mut() } {
            *out = unsafe { state(ctx).position };
        }
    }

    extern "C" fn message(ctx: *mut c_void, bytes: *const u8, len: usize) {
        if bytes.is_null() || len == 0 {
            unsafe { state(ctx).message.clear(); }
            return;
        }
        let text = unsafe { std::slice::from_raw_parts(bytes, len) };
        unsafe { state(ctx).message = String::from_utf8_lossy(text).into_owned(); }
    }

    fn mock_host(game: &mut MockGame) -> Host {
        Host {
            ctx: (game as *mut MockGame).cast(),
            get_block,
            set_block,
            give,
            player_pos,
            message,
        }
    }

    #[test]
    fn game_api_forwards_world_player_inventory_and_messages() {
        let mut game = MockGame {
            block_id: 42,
            position: [12.5, 64.0, -3.25],
            ..MockGame::default()
        };
        let host = mock_host(&mut game);
        let api = host.api();

        assert_eq!(api.world().get_block_id(BlockPos::new(1, 2, 3)), 42);
        api.world().set_block(BlockPos::new(4, 5, 6), 7);
        api.inventory().give(16, 2);
        assert_eq!(api.player().position(), Vec3::new(12.5, 64.0, -3.25));
        api.message("Привет, NexusLoad!");

        assert_eq!(game.last_set, Some((BlockPos::new(4, 5, 6), 7)));
        assert_eq!(game.given, Some((16, 2)));
        assert_eq!(game.message, "Привет, NexusLoad!");
    }

    #[test]
    fn inventory_ignores_zero_count() {
        let mut game = MockGame::default();
        let host = mock_host(&mut game);
        host.api().inventory().give(5, 0);
        assert_eq!(game.given, None);
    }

    #[test]
    fn block_events_are_typed_and_unknown_events_are_rejected() {
        assert_eq!(
            BlockEvent::from_raw(EVENT_BREAK, 1, 2, 3, 4),
            Some(BlockEvent {
                kind: EventKind::BlockBreak,
                position: BlockPos::new(1, 2, 3),
                block_id: 4,
            })
        );
        assert_eq!(BlockEvent::from_raw(999, 1, 2, 3, 4), None);
    }
}
