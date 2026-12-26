# Rhai scripting support

<sub>Status: **IN DEVELOPMENT** — not available in the current build.</sub>

NexusLoad is intended to support script-based mods written in [Rhai](https://rhai.rs/), in addition to native Rust plugins.

## Planned authoring experience

A future script mod may look like this:

```rhai
// Concept only: this file is not executable in the current NexusLoad release.
fn on_init(api) {
    api.message("Hello from a Rhai mod!");
}

fn on_tick(api, dt) {
    // Game callbacks will be defined by the stable Nexus API.
}
```

## Planned work

- [ ] Add a Rhai runtime to NexusLoad.
- [ ] Define a versioned script API that maps to the existing Nexus host functions.
- [ ] Discover script packages separately from native plugin libraries.
- [ ] Add per-mod configuration and clear load/runtime diagnostics.
- [ ] Restrict available engine operations and set execution limits.
- [ ] Add script examples and automated tests.

## Current limitations

- No Rhai dependency is included in the loader.
- `.rhai` files are not discovered or executed.
- The example plugin is still written in Rust.
- The script API and package format are not final.

This page will be updated when an executable Rhai implementation is merged.
