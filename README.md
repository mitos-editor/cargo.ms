# Cargo for Mitos

Open a file in a Rust project. Use `:cargo.packages` to open a package’s `Cargo.toml`. Use `:cargo.check` to run `cargo check` from the saved file’s directory and jump to a compiler message.

Run `:cargo.check --workspace` at any depth to check all packages from a
workspace with a top-level `Cargo.toml`. Add `"plugins"` to your status line
to keep the result visible until a Rust file, manifest or lockfile changes.

Both commands use Cargo in offline mode. Fetch missing dependencies first. The picker shows up to 200 entries in the Mitos workspace. Cargo can run build scripts and procedural macros during a check.

## Install

Check that `ms --health --summary` shows plugin API 0.4, then run

```fish
ms --install-plugin mitos-editor/cargo.ms
```

For older editors, pin a release in your [Mitos config](https://github.com/mitos-editor/mitos/blob/main/book/src/plugins.md#keep-your-plugin-list-in-configtoml).
Use [v0.3.0](https://github.com/mitos-editor/cargo.ms/releases/tag/v0.3.0) for API 0.3 and [v0.1.0](https://github.com/mitos-editor/cargo.ms/releases/tag/v0.1.0) for API 0.2.

## Build locally

With Rust, `wasm-tools` and Mitos installed, run

```fish
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/mitos_cargo.wasm -o plugin.wasm
ms --package-plugin . cargo.tar.gz
```
