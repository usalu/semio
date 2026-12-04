#!/bin/sh
set -eu
ticket=$(dirname "$0")
tool="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
export SEMIO_TICKET_LOCK=retireframeworklock SEMIO_TICKET_MANIFEST=🧰️framework/Cargo.toml SEMIO_CROSS_CARGO="$tool/cargo"
exec "$HOME/.local/bin/python3.12" "$ticket/verify-native.py" workspace-owned-retirement test --locked -p semio-framework-filesystem-workspace --lib owned_retirement
