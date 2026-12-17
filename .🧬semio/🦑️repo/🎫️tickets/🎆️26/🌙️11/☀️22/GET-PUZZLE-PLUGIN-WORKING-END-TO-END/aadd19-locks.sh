#!/usr/bin/env bash
# 🔒 aadd19 check locks of all workspaces; refresh failing ones with pre-image. Usage: aadd19-locks.sh
root=/home/deck/semio; T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
tc=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" PATH="$tc:$PATH" CARGO_TARGET_DIR="$root/.cache/s/ret" CARGO_BUILD_BUILD_DIR="$root/.cache/s/ret/b"
python3 - <<PY > "$G/aadd19-ws.txt"
import json;print("\n".join(w[:-len("Cargo.toml")].rstrip("/") or "." for w,v in json.load(open("$G/aadd19-members.json")).items() if "members" in v))
PY
: > "$G/aadd19-lock-results.tsv"
while read -r d; do
  cd "$root/$d" || continue
  if "$tc/cargo" metadata --offline --locked --format-version 1 >/dev/null 2>"$G/aadd19-err.tmp"; then echo -e "ok\t$d" >> "$G/aadd19-lock-results.tsv"; continue; fi
  n=$(echo "$d" | tr '/' '_' | tr -c 'A-Za-z0-9_.\n' '_' | tail -c 80)
  cp -p Cargo.lock "$G/aadd19-$n.lock.pre" 2>/dev/null
  "$tc/cargo" update --workspace --offline >"$G/aadd19-upd-$n.log" 2>&1
  if "$tc/cargo" metadata --offline --locked --format-version 1 >/dev/null 2>"$G/aadd19-err-$n.log"; then echo -e "refreshed\t$d\t$n" >> "$G/aadd19-lock-results.tsv"; else echo -e "FAIL\t$d\t$n" >> "$G/aadd19-lock-results.tsv"; fi
done < "$G/aadd19-ws.txt"
rm -f "$G/aadd19-err.tmp"; echo done >> "$G/aadd19-lock-results.tsv"
