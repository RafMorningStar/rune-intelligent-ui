# Rune Intelligent UI verification

This is the post-recovery reconstruction of the companion suite. It lives on the independent
`rune-verification` branch and uses the adjacent application checkout's fixtures and protocol parser.
The application checkout keeps its upstream contribution policy on automated tests.

```sh
git clone --single-branch --branch rune-intelligent-ui \
  https://github.com/RafMorningStar/rune-intelligent-ui.git opencode-rune
git clone --single-branch --branch rune-verification \
  https://github.com/RafMorningStar/rune-intelligent-ui.git rune-ui-verification
```

The audited source commit is `67a8c5f652adcb9246a66632cb42bd247fa28c01`. The report is available
in the application checkout at `docs/intelligent-ui/recovery-verification.md`.

## Build and run

Install Rust 1.99.1, Python 3.10 or newer, and the native development packages in
`opencode-rune/.github/workflows/opencode-rune-linux-build.yml`. Native offscreen replay requires
a Vulkan loader and a Vulkan driver. Mesa lavapipe works on Linux without a physical GPU.

```sh
(cd opencode-rune && rustup toolchain install)
(cd opencode-rune && CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  cargo build --locked -p opencode-desktop --no-default-features)
cargo +1.99.1 test --locked --manifest-path rune-ui-verification/Cargo.toml
python3 rune-ui-verification/evaluation.py
python3 rune-ui-verification/desktop.py --out native-replay
python3 rune-ui-verification/fixtures.py --out fixture-replay
```

Use `evaluation.py --corpus-only` for the corpus check without a built binary. The loopback uses a
deterministic service and real Rune validation. The native scripts use deterministic assistant text.
Live model evaluation uses the separate `docs/intelligent-ui/evaluation/run.py` procedure and configured OpenCode providers.

To exercise the production CLI handler without building the renderer, compile the companion's
`validator` example and pass it to the loopback check.

```sh
cargo +1.99.1 build --locked --manifest-path rune-ui-verification/Cargo.toml --example validator
python3 rune-ui-verification/evaluation.py --binary rune-ui-verification/target/debug/examples/validator
```

If Zig cannot download dependencies through a proxy on Linux x86_64, the companion
`prepare-ghostty-linux.sh` stages the pinned dependencies with curl and verifies Zig's package
hashes before building. Use its resulting archive with the same desktop build command.

```sh
bash rune-ui-verification/prepare-ghostty-linux.sh "$PWD/rune-build-deps"
(cd opencode-rune && GHOSTTY_VT_LIB="$PWD/../rune-build-deps/ghostty-out/lib/libghostty-vt.a" \
  CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  cargo build --locked -p opencode-desktop --no-default-features)
```
