#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE"
D=/private/tmp/claude-501/s/721204036117/scratchpad/lw; rm -rf "$D"; mkdir -p "$D/tree/w/a/src" "$D/tree/w/b/src" "$D/origins/g1-m99/segments"
cd "$D/tree/w" || exit 9
printf '[workspace]\nmembers=["a","b"]\n' > Cargo.toml
printf '[package]\nname="a"\n' > a/Cargo.toml; printf '[package]\nname="b"\n' > b/Cargo.toml; : > a/src/lib.rs; : > b/src/lib.rs
man_fit() { printf '[package]\nname="a"\n' > a/Cargo.toml; }
man_new() { printf '[package]\nname="a"\n[dependencies]\nb={path="../b"}\n' > a/Cargo.toml; h=$(shasum -a 256 a/Cargo.toml | cut -c1-64); printf '{"hlc":"1798700000000-000000-g1-m99","operation":"put","path":"w/a/Cargo.toml","sha256":"%s"}\n{"hlc":"1798709000000-000000-g1-server","operation":"put","path":"w/a/Cargo.toml","sha256":"%s"}\n' "$h" "$h" > "$D/origins/g1-m99/segments/1.jsonl"; }
lock_fit() { printf 'version = 4\n[[package]]\nname = "a"\nversion = "0"\n[[package]]\nname = "b"\nversion = "0"\n' > Cargo.lock; }
lock_new() { printf 'version = 4\n[[package]]\nname = "a"\nversion = "0"\ndependencies = [\n "b",\n]\n[[package]]\nname = "b"\nversion = "0"\n' > Cargo.lock; }
printf '{"hlc":"1798700000000-000000-g1-m99","operation":"put","path":"w/a/Cargo.toml","sha256":"x"}\n' > "$D/origins/g1-m99/segments/1.jsonl"
run() { nice -n 10 bun "$T/locks-watch.ts" --once --root="$D/tree" --state="$D/state.json" --log="$D/log.jsonl" --journals="$D/origins" --wait=${W:-1}; }
step() { echo "== $1"; : > "$D/mark"; before=$( [ -f "$D/log.jsonl" ] && wc -l < "$D/log.jsonl" || echo 0 ); run; [ -f "$D/log.jsonl" ] && tail -n +$((before + 1)) "$D/log.jsonl"; }
lock_fit; step "fits: nothing logged"
man_new; step "manifest ahead: one misfit from g1-m99"
step "again (restart): nothing"
lock_new; step "mended: one fits"
man_fit; step "lock ahead: one misfit"
man_new; step "manifest follows: one fits"
man_fit; lock_fit; : "back to fit"
man_new; lock_fit; ( sleep 3; cd "$D/tree/w" && lock_new ) & W=8; step "late second half: nothing"; wait
printf 'version = 4\n[[package]]\nname = "a"\nversion = "0"\n' > Cargo.lock; man_fit; step "lock behind a crate: one misfit"
lock_fit; step "mended: one fits"
printf '[[[' > Cargo.lock; step "unreadable lock: not judged, not fits"
