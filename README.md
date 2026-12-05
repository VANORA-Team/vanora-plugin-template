# Vanora Plugin Template

Build a Vanora v2 WebAssembly Component (`vanora:plugin@2.0.0`) in Rust. This repository includes its own Cargo workspace, lockfile, and a copy of the Vanora SDK and WIT interface.

The `/template-hello [name]` slash command sends a greeting prompt to the model. The `template_echo` tool returns the input `text` verbatim. Both run with the default plugin permissions in `plugin.json`.

## Build and try it

Use stable Rust and a Vanora version that supports `vanora plugin dev` and `vanora plugin pack`. Cargo fetches third-party dependencies from crates.io on the first build.

```sh
rustup target add wasm32-unknown-unknown
cargo test --locked
VANORA_PLUGIN_BUILD_CMD='cargo build --release --locked --target wasm32-unknown-unknown' \
  vanora plugin dev --once
vanora --plugin .
```

The `wasm32-unknown-unknown` target keeps the guest limited to the imports defined by the Vanora WIT interface. `vanora plugin dev` wraps the compiled module as a component and writes it to `plugin.wasm`. Omit `--once` to rebuild when source files change. In the TUI, enter `/template-hello Ada`.

In PowerShell, set `$env:VANORA_PLUGIN_BUILD_CMD = 'cargo build --release --locked --target wasm32-unknown-unknown'` before running `vanora plugin dev --once`.

## Customize the plugin

1. Update the package name, version, and description in `Cargo.toml` and the `id`, `name`, version, and description in `plugin.json`.
2. Edit the command, tool, and tool input schema in `src/lib.rs`. `register` exposes the command and tool, and `export_plugin!` exports the WIT callbacks. The tests exercise the plugin through the SDK's `NativePluginRunner`.
3. Declare any host capabilities your plugin needs in `plugin.json` under `permissions`.
4. Run `cargo check` to update the lockfile after changing the Cargo manifest, then run the checks below.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked --target wasm32-unknown-unknown
```

## Package and install

Build `plugin.wasm` using the command above, then package and install it.

```sh
vanora plugin pack
vanora plugin add ./vanora-plugin-template-0.1.0.vpkg
```

`pack` names the archive using the manifest's `id` and `version` and includes files from the plugin directory. Package from a clean checkout after building `plugin.wasm`. Add `--project` to `vanora plugin add` to install into the current project.

## SDK source

`vendor/vanora-plugin-sdk` and `wit/vanora.wit` come from Vanora commit `ed78befc604d7cf7708033bcbc2056fbda934843` under GPL-3.0-or-later. Update the WIT interface and lockfile alongside the SDK when upgrading. The starter follows the `grill-me` example and the `vanora plugin new` scaffold from that revision.
