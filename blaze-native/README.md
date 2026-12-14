# BLAZE Native Core

Rust performance primitives for launcher-side work.

## Included

- Bounded background worker pool (1–4 threads; leaves a logical CPU available when possible).
- Parallel SHA-1 verification for Minecraft assets, streamed in 256 KiB chunks.
- C ABI smoke-test functions for a future JNI bridge.
- Release profile configured for LTO and optimized native output.

## Build and test

Requires Rust and Cargo:

```sh
cargo test --manifest-path blaze-native/Cargo.toml
cargo build --manifest-path blaze-native/Cargo.toml --release
```

## Android status

This crate is **not yet integrated into the Android Gradle/NDK build** and is not currently called by the launcher. The exported C ABI is a starting point for JNI integration. Android builds need the matching Rust target and NDK linker configuration for each ABI (including separate ARMv7 and ARM64 targets), followed by device testing.

The asset verifier is intended for downloads/install operations, not the Minecraft render loop. It can make multi-file verification faster on suitable devices, but storage speed and thermal limits can dominate. It does not claim to increase in-game FPS by itself.
