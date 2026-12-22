# Cargo for Mitos

Open a file in a Rust project. Use `:cargo.packages` to open a package’s `Cargo.toml`. Use `:cargo.check` to run `cargo check` from the saved file’s directory and jump to a compiler message.

Both commands use Cargo in offline mode. Fetch missing dependencies first. The picker shows up to 200 entries in the Mitos workspace. Cargo can run build scripts and procedural macros during a check.

## Install

Use the experimental Mitos plugin API 0.2. Check your version with
`ms --health --summary`.

```fish
ms --install-plugin mitos-editor/cargo.ms
```

In an open editor, run `:plugin-reload cargo`. Only run tools in a project you trust. Use `:workspace-trust` to review access.

## Build locally

With Rust, `wasm-tools` and Mitos installed, run

```fish
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/mitos_cargo.wasm -o plugin.wasm
ms --package-plugin . cargo.tar.gz
```
