# NexusLoad plugin API

This document describes the API that can be used by native Rust mods.

## Compatibility

The current game bridge is **ABI 2**. This update keeps the C-compatible
`Host` and `Extension` layouts unchanged, so existing MRE 0.13 builds and
plugins remain compatible.

The high-level Rust API is a safe wrapper around the five functions that the
game currently provides. It does not invent engine features that are not
present in the game DLL. Adding entity, chat, rendering, keyboard, sound,
screen, or richer inventory APIs requires implementing matching callbacks in
the MRE source and then incrementing the ABI.

## Mod entry points

Every native mod must export:

```rust
#[no_mangle]
pub extern "C" fn nexus_abi() -> u32 {
    mc_api::ABI
}
```

The following callbacks are optional:

| Export | Signature | Called when |
|---|---|---|
| `nexus_init` | `unsafe extern "C" fn(*const Host)` | First game tick after the extension is registered |
| `nexus_tick` | `unsafe extern "C" fn(*const Host, f32)` | Every game tick; `dt` is seconds |
| `nexus_event` | `unsafe extern "C" fn(*const Host, u32, i32, i32, i32, u8)` | A supported block event is emitted |

Callbacks execute on the game thread. Do not retain `Host`, its context pointer,
or data borrowed from the game after the callback returns. Do not call the
game API from another thread. Native mods run inside the game process and are
not sandboxed.

## High-level API

Convert the pointer at the start of a callback, then keep the wrapper local:

```rust
#[no_mangle]
pub unsafe extern "C" fn nexus_init(host: *const mc_api::Host) {
    let Some(host) = (unsafe { host.as_ref() }) else {
        return;
    };

    let api = host.api();

    // Player
    let pos = api.player().position();

    // World
    let block = api.world().get_block_id(mc_api::BlockPos::new(
        pos.x.floor() as i32,
        pos.y.floor() as i32,
        pos.z.floor() as i32,
    ));

    // Inventory
    api.inventory().give(16, 2);

    // HUD / notification
    api.message(&format!("Block ID: {block}"));
}
```

### World

- `api.world().get_block_id(BlockPos) -> i32` reads the raw block ID returned
  by the game. The raw integer is preserved because the game may use negative
  sentinel values.
- `api.world().set_block(BlockPos, BlockId)` requests a block update.

### Player

- `api.player().position() -> Vec3` reads the current player position.

### Inventory

- `api.inventory().give(ItemId, count)` asks the game to give an item.
  A zero count is ignored by the wrapper.

### Messages

- `api.message(&str)` sends UTF-8 text to the game's existing message callback.
- `Host::show(&str)` remains available for compatibility with older examples.

## Block events

The event constants currently emitted by the game bridge are:

- `EVENT_BREAK = 1`
- `EVENT_PLACE = 2`

Use `BlockEvent::from_raw` to parse the raw callback arguments:

```rust
let Some(event) = mc_api::BlockEvent::from_raw(kind, x, y, z, block_id) else {
    return; // unknown event type
};

match event.kind {
    mc_api::EventKind::BlockBreak => {
        // event.position and event.block_id are available here
    }
    mc_api::EventKind::BlockPlace => {}
}
```

`BlockPos`, `Vec3`, `BlockEvent`, `EventKind`, `BlockId`, and `ItemId` are
provided by `mc-api`.

## Important limitation

This API is complete for the functions that the current MRE 0.13 bridge
actually exposes. It is not yet a full game-engine API. The loader repository
does not contain the MRE game source, so capabilities such as entity access,
chat interception, rendering hooks, key input, screen controls, sounds,
world/chunk enumeration, and item-stack inspection cannot safely be added
until their game-side implementations and ABI definitions are available.
