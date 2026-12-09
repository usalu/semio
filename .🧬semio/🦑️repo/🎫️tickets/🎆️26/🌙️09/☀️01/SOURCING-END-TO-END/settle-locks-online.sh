#!/usr/bin/env bash
# 🔒️ Probes every listed Cargo.lock online (registry index refreshed as the gate does) with the gate's own probe (`cargo update --workspace --locked `) and settles the stale ones with the gate's own refresh (`cargo update --workspace `); never changes an external version.
cd "$(git rev-parse --show-toplevel)" || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/locks"; mkdir -p "$G"; : > "$G/settle-online.txt"
B="$HOME/.rustup/toolchains/$(sed -n 's/^channel *= *"\(.*\)"/\1/p' rust-toolchain.toml)-aarch64-apple-darwin/bin"
[ -x "$B/cargo" ] || B="$(ls -d "$HOME"/.rustup/toolchains/"$(sed -n 's/^channel *= *"\(.*\)"/\1/p' rust-toolchain.toml)"-*/bin | head -1)"
run(){ env -i HOME="$HOME" PATH="$B:/usr/bin:/bin" CARGO_HOME="$PWD/.cache/b/r/m/cargo/home" RUSTUP_HOME="$HOME/.rustup" "$B/cargo" update --workspace  "$@" --manifest-path "./$dir/Cargo.toml"; }
while IFS= read -r lock; do
  dir="$(dirname "$lock")"
  if run --locked > /dev/null 2>&1; then echo "CURRENT $dir" >> "$G/settle-online.txt"; continue; fi
  if run > "$G/last.txt" 2>&1 && run --locked > /dev/null 2>&1; then echo "SETTLED $dir" >> "$G/settle-online.txt"; else echo "FAILED $dir :: $(grep -m1 '^error' "$G/last.txt" | cut -c1-200)" >> "$G/settle-online.txt"; fi
done < "$1"
echo finished >> "$G/settle-online.txt"
