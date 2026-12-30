export RUSTC=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER=
export RUSTUP_TOOLCHAIN=nightly-2026-07-20 CARGO_TERM_COLOR=never SEMIO_LANGUAGE=en CARGO_INCREMENTAL=0
T=${LANE:-check}; export CARGO_TARGET_DIR=$HOME/.sbct/t/$T CARGO_BUILD_BUILD_DIR=$HOME/.sbct/t/$T/b
CARGO=$HOME/.cargo/bin/cargo
SRC=$HOME/.sbct/ccy
COMP="$SRC/🌎️hub/🧩️compositions/🏙️bim/🧩️component/📦️packages/🦀️rust/Cargo.toml"
export CARGO_HOME=$HOME/.sbct/cargohome
