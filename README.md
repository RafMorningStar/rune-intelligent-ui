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

## Phase III companion

For the Phase III archive, extract this directory beside the Phase III application checkout.
Keep the source checkout named `opencode-rune`. The source report identifies the prerequisite
for the cumulative Git bundle. This package retains all Phase II replays and also tests bounded
list filtering, revision admission and migration, settings restoration, compatibility, and
diagnostics. Evidence from the Phase III run is under `evidence/phase-iii/`.

```sh
cargo +1.99.1 test --locked --manifest-path rune-ui-verification/Cargo.toml
(cd opencode-rune && bash scripts/guardrails.sh)
python3 rune-ui-verification/evaluation.py --revision --out phase-iii-loopback
python3 rune-ui-verification/desktop.py --out phase-iii-baseline-replay
python3 rune-ui-verification/fixtures.py --out phase-iii-fixture-replay
python3 rune-ui-verification/revision_replay.py --out phase-iii-revision-replay
cargo +1.99.1 run --locked --release --manifest-path rune-ui-verification/Cargo.toml \
  --example benchmark -- opencode-rune/docs/intelligent-ui/examples/poisson.md
```

For the Phase II comparison, extract this companion a second time next to a clean
`opencode-rune` at `78dc91ae0b2d2ab9906abce51999021df2a4bfe1` and run the same benchmark
command there. The example uses the same Phase I Poisson document in both checkouts.

The replay scripts require a Linux Vulkan driver and a valid writable `XDG_RUNTIME_DIR`. When
both hardware and software ICDs are installed, set `VK_DRIVER_FILES` to the manifest for lavapipe
to reproduce the software-rendered evidence. Each replay requires a new output directory. The
restart test uses an isolated database below its output directory.
