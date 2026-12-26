# MRE 0.13 integration

NexusLoad is loaded by the `mre-run` profile system. The MRE 0.13 launcher reads the profile's `loader` field, loads the specified dynamic library, and calls:

```rust
extern "C" fn loader_main(path: *const u8, len: usize) -> i32
```

NexusLoad then opens the MRE game library, registers the extension, and calls `mre_main`.

## Required game exports

The game library must export both:

- `mre_extend(*const mc_api::Extension) -> bool`
- `mre_main() -> i32`

In the supplied MRE 0.13 source, `mre_extend` is implemented in `crates/client/src/extension.rs`. Re-export it from the `mre_game` crate root in `crates/client/src/lib.rs`:

```rust
mod extension;
pub use extension::mre_extend;
```

The `mre_main` entry point is already declared at the crate root. A minimal patch is included at [mre-integration.patch](mre-integration.patch).

The API structure used by NexusLoad is kept in sync with the supplied MRE source's `crates/api/src/lib.rs`; both use ABI version 2. If the game-side API layout changes, update `api/src/lib.rs` and increment `ABI` before publishing a compatible loader.

## Rebuild order

1. Apply the export re-export in the MRE source.
2. Build and package MRE 0.13.
3. Build NexusLoad with Cargo.
4. Run `install.bat` or `install.sh` against the generated game folder.
5. Start the generated Nexus profile.

The install scripts do not rebuild MRE and cannot add missing exports to an already packaged game library.
