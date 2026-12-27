# NexusLoad

**NexusLoad** is a native mod loader for **Minecraft Rust Edition (MRE) 0.13**.

It adds a `MODS` entry to the game's menu, loads native plugin libraries from the game's `mods/` directory, and forwards game ticks and block events to enabled plugins.

<p align="center">
  <a href="https://github.com/vovapro01345/Modloader_NexusLoad/releases/latest"><strong>Latest releases</strong></a>
  ·
  <a href="https://vovapro01345.github.io/Modloader_NexusLoad/"><strong>Project page</strong></a>
  ·
  <a href="docs/api.md"><strong>Plugin API reference</strong></a>
  ·
  <a href="docs/rhai-roadmap.md"><strong>Rhai roadmap</strong></a>
</p>

![CI](https://github.com/vovapro01345/Modloader_NexusLoad/actions/workflows/ci.yml/badge.svg)
![Release](https://github.com/vovapro01345/Modloader_NexusLoad/actions/workflows/release.yml/badge.svg)

## Features

- Native Rust plugins built as dynamic libraries.
- A shared, versioned C ABI in `api/`.
- A safe, ergonomic Rust facade for the current game API: world blocks, player position, item grants, and messages.
- Typed block events and stable callback signatures.
- Automatic plugin discovery in `mods/`.
- A `MODS` menu page with enable/disable state.
- UTF-8-safe menu text and safer mod-state file updates.
- Windows, Linux and macOS build workflows.
- Automatic release archives when a `v*` tag is pushed.

**Rhai scripting: in development.** Script-based mods are not loadable yet; see [the roadmap](docs/rhai-roadmap.md).

## Repository layout

```text
api/                 Shared MRE/NexusLoad C ABI and safe Rust API (ABI 2)
loader/              NexusLoad cdylib loaded by mre-run
example-mod/         Example native plugin using the high-level API
resourcepacks/       Standalone Minecraft Java resource-pack example
docs/                Project page, API reference, integration notes and roadmap
.github/workflows/   CI, release builds and GitHub Pages deployment
build.bat / build.sh Build NexusLoad and the example plugin
install.bat / .sh    Install into an existing MRE game folder
```

## Requirements

- Minecraft Rust Edition **0.13**.
- A build of MRE whose client library exports `mre_extend` and `mre_main`.
- Rust toolchain with Cargo.
- Windows: the MRE distribution folder containing `mre-run.exe` and `versions/`.
- Linux/macOS: the MRE distribution folder containing `mre-run` and `versions/`.

## Build

From the repository root:

**Windows**

```bat
build.bat
```

**Linux / macOS**

```sh
chmod +x build.sh install.sh
./build.sh
```

The workspace produces the loader and example plugin in `target/release/`.

## Install into an existing MRE instance

The installer builds the workspace, copies the loader to `libraries/`, copies the example plugin to `mods/`, and creates a separate `nexus-<version>` profile plus a start script.

**Windows**

```bat
install.bat "C:\path\to\dist\MinecraftRust"
```

Then launch:

```bat
"C:\path\to\dist\MinecraftRust\start-nexus.bat"
```

**Linux / macOS**

```sh
./install.sh "/path/to/dist/MinecraftRust"
```

Then launch `start-nexus.sh` from the game folder.

The installer does not rebuild MRE. The matching game build must already be present. See [the MRE integration note](docs/mre-integration.md) before building a custom MRE source checkout.

## Writing a Rust plugin

A plugin is a `cdylib` that exports `nexus_abi` and one or more callbacks. The example in `example-mod/` is the canonical starting point.

Required export:

```rust
#[no_mangle]
pub extern "C" fn nexus_abi() -> u32 {
    mc_api::ABI
}
```

Optional exports:

| Export | Signature | Purpose |
|---|---|---|
| `nexus_init` | `unsafe extern "C" fn(*const Host)` | Called once on the first game tick |
| `nexus_tick` | `unsafe extern "C" fn(*const Host, f32)` | Called each game tick |
| `nexus_event` | `unsafe extern "C" fn(*const Host, u32, i32, i32, i32, u8)` | Called for supported block events |

The high-level API is available as `host.api()`. It exposes `world()`, `player()`, `inventory()`, and `message()`. See [docs/api.md](docs/api.md) for full signatures, examples, ABI rules, and current limitations.

The current event constants are `EVENT_BREAK = 1` and `EVENT_PLACE = 2`. The plugin receives a temporary `Host` pointer; do not retain it after a callback returns.

On Windows, put `.dll` plugins in `mods/`. On Linux use `.so`; on macOS use `.dylib`. The plugin filename (without extension) is its display name in the MODS page.

## Enabling and disabling plugins

Open **MODS** in the MRE main menu and select a plugin. Its enabled/disabled state is stored in `mods/disabled.txt`. Restart the game for the change to take effect.

## X-ray resource pack example

A standalone [Nexus Xray pack](resourcepacks/nexus-xray-26.4/) is included for **Minecraft Java 26.4**. It uses standard Java resource-pack paths and makes common underground terrain textures transparent while leaving ore textures unchanged.

This is **not loaded by NexusLoad**. The loader currently has no resource-pack callback, and MRE 0.13's resource-pack format is not present in this repository. Do not assume the Java pack will work in MRE without a matching game-side resource-pack implementation.

## Releases and automated builds

Push a version tag such as `v1.0.1` to trigger the release workflow:

```sh
git tag v1.0.1
git push origin v1.0.1
```

GitHub Actions builds Windows, Linux and macOS archives and attaches them to a GitHub Release automatically. The build workflow also runs on pushes to `main` and pull requests.

## Rhai scripting — in development

Rhai support is planned so that mod authors can write scripts instead of compiling Rust dynamic libraries. It is **not implemented yet** and no `.rhai` files are executed by this version. Follow [docs/rhai-roadmap.md](docs/rhai-roadmap.md) for the planned direction.

## Security note

Native plugins execute inside the game process with the current user's permissions. They are not sandboxed. Only install plugins whose source and dependencies you trust.

## License

MIT. See [LICENSE](LICENSE).
