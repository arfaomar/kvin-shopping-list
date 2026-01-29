# Lab 9: Shopping List Web Application

**Important note:** 
This project depends on the local kvin crate via a Cargo path dependency.
The kvin repository must be placed next to this repository.

```bash
cargo build
rustup target add wasm32-unknown-unknown --toolchain stable-x86_64-pc-windows-msvc
cargo build --manifest-path frontend\Cargo.toml --target wasm32-unknown-unknown
```

```bash
# frontend:
trunk serve --open
# backend:
cargo run -p shopping-list-backend
```