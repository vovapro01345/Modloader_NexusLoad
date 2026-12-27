# Apply NexusLoad update

This archive contains replacement files and additions for `vovapro01345/Modloader_NexusLoad`.

## Apply

1. Extract this archive into the repository root, preserving folders and allowing replacement of existing files.
2. Run `cargo test --workspace`.
3. Run `cargo build --release --workspace`.
4. Review the diff, then commit and push to `main`.

## Included changes

- `api/src/lib.rs`: safe Rust facade over the existing ABI 2 host functions, typed block coordinates/events, and API unit tests.
- `loader/src/lib.rs`: UTF-8-safe menu text, more robust disabled-mod persistence, null-host checks, sanitized tick delta, deterministic mod listing, and loader tests.
- `example-mod/src/lib.rs`: rewritten to use the high-level API.
- `docs/api.md` and `README.md`: API documentation and limitations.
- `resourcepacks/nexus-xray-26.4/`: standard Java Edition 26.4 X-ray pack source.

## Compatibility notes

The native ABI layout remains at version 2. This update does not add engine functions that the current MRE game DLL does not provide. Entity, rendering, chat, input, sound, chunk, and full inventory APIs still require corresponding game-side implementation and a coordinated ABI update.

The X-ray pack is made for **Minecraft Java 26.4**. NexusLoad does not currently register a resource-pack loading callback, and this repository does not contain MRE's resource-pack implementation, so compatibility with MRE 0.13 is not confirmed.

## Validation

The resource-pack ZIP was checked for archive integrity. Rust tests/build could not be run in this environment because Cargo is not installed; run the commands above after applying the files.
