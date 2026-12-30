#!/bin/sh
set -u
T=$(cd "$(dirname "$0")" && pwd); cd "$T/../../../../../../.." || exit 2
export SEMIO_LANGUAGE=en 
O="$T/🗑️generated"; mkdir -p "$O"
python3 -I "$T/ensure-reverted-manifests.py" && python3 -I "$T/ensure-console-lines.py" || exit 3
CHANNEL=$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)
BIN=$(dirname "$(rustup which --toolchain "$CHANNEL" cargo)")
CARGO_HOME="$HOME/.l/3f08/x/p-16c1dec9/m/cargo/home" CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0 PATH="$BIN:$PATH" RUSTC="$BIN/rustc" RUSTC_WRAPPER= "$BIN/cargo" update --workspace --offline > "$O/install-lock.log" 2>&1 || { tail -5 "$O/install-lock.log"; exit 4; }
[ "$(grep -c '^name = "semio-framework-repo-dashboard-console' Cargo.lock)" = 8 ] || { echo "lock incomplete"; exit 4; }
BUN=$(find "$HOME/Library/Caches/semio/runtimes/bun" -maxdepth 3 -type f -name bun | head -1)
SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_DOWNLOADS=off "$BUN" "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🔤️names/🟦️.ts" --release --language=en > "$O/install-names.log" 2>&1 || { grep -v "^checking" "$O/install-names.log" | tail -8; exit 5; }
PRE="./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🧾️install/🟦️.ts"; [ -f "$PRE" ] || PRE="$T/install-preflight-check.ts"
CARGO_HOME="$HOME/.l/3f08/x/p-16c1dec9/m/cargo/home" PATH="$BIN:$PATH" RUSTC="$BIN/rustc" SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_DOWNLOADS=off "$BUN" --no-install "$PRE" "$PWD" || exit 5
[ "${1:-}" = check ] && { echo "ready"; exit 0; }
CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0 GOTOOLCHAIN=local SEMIO_REPO_DOWNLOADS=off repo run repo-mcp:install > "$O/install.log" 2>&1
code=$?; echo "install rc=$code"; grep -vE "capacity\]" "$O/install.log" | tail -25 | cut -c1-400; exit $code
