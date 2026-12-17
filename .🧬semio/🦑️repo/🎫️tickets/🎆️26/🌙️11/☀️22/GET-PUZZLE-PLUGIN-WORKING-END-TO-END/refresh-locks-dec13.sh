#!/usr/bin/env bash
# 🔒 Refreshes the stale Cargo.locks in refresh-candidates.tsv one after another, keeping only local-package changes and restoring everything else from backup. Usage: refresh-locks-dec13.sh <from-index> <to-index>
set -u
R=/home/deck/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated"
B="$G/lock-backup"
H="$G/refresh-helper.py"
res="$G/refresh-results.tsv"
from=$1 to=$2
tc=$R/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$R/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$R/.cache/s/ret"
mkdir -p "$B"
touch "$res" "$B/index.tsv"
md5of() { md5sum "$1" | cut -d' ' -f1; }
record() { printf '%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4" >> "$res"; }
while IFS=$'\t' read -r idx rel; do
  [ "$idx" -ge "$from" ] && [ "$idx" -le "$to" ] || continue
  lock="$R/$rel"; dir=$(dirname "$lock"); man="$dir/Cargo.toml"; bak="$B/$idx.lock"
  if python3 -I "$H" inuse "$dir" > "$B/$idx.inuse" 2>&1; then
    record "$idx" "$rel" skipped "workspace in use: $(tr '\n' ' ' < "$B/$idx.inuse" | cut -c1-300)"
    continue
  fi
  cp "$lock" "$bak" || { record "$idx" "$rel" rejected "backup copy failed"; continue; }
  md5_b=$(md5of "$bak")
  printf '%s\t%s\t%s\n' "$idx" "$md5_b" "$rel" >> "$B/index.tsv"
  if [ "$(md5of "$lock")" != "$md5_b" ]; then record "$idx" "$rel" skipped "live file changed after backup; left alone"; continue; fi
  (cd "$dir" && "$tc/cargo" update --workspace --offline --manifest-path "$man") > "$B/$idx.update.log" 2>&1
  urc=$?
  md5_n=$(md5of "$lock")
  restore() {
    if [ "$(md5of "$lock")" = "$md5_n" ]; then cp "$bak" "$lock"; echo "restored"; else echo "live file changed by someone else; not restored"; fi
  }
  if [ "$urc" != 0 ]; then
    detail="cargo update failed rc=$urc: $(grep -m1 -E '^error' "$B/$idx.update.log" | cut -c1-240); $( [ "$md5_n" = "$md5_b" ] && echo unchanged || restore )"
    record "$idx" "$rel" rejected "$detail"; continue
  fi
  if [ "$md5_n" = "$md5_b" ]; then
    record "$idx" "$rel" rejected "cargo update made no change"; continue
  fi
  verdict=$(python3 -I "$H" compare "$bak" "$lock" 2>&1); vrc=$?
  if [ "$vrc" != 0 ]; then
    record "$idx" "$rel" rejected "$verdict; $(restore)"; continue
  fi
  (cd "$dir" && "$tc/cargo" metadata --locked --offline --format-version 1 --manifest-path "$man" > /dev/null 2> "$B/$idx.meta.err")
  mrc=$?
  if [ "$mrc" != 0 ]; then
    record "$idx" "$rel" rejected "locked metadata failed rc=$mrc: $(grep -m1 -E '^error' "$B/$idx.meta.err" | cut -c1-240); $(restore)"; continue
  fi
  record "$idx" "$rel" refreshed "$verdict; metadata ok"
done < "$G/refresh-candidates.tsv"
echo BATCH-DONE "$from" "$to" >> "$res"
