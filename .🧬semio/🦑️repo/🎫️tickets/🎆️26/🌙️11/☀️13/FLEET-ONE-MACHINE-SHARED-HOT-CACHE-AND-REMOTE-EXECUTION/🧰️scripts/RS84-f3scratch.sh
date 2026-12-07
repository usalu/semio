#!/bin/zsh
# usage: RS84-f3scratch.sh : proof stage of F3b7b -> scratch clone of the workspace manifests + framework with the stage laid over -> cargo check of the affected crates (private target dir)
T=${0:A:h:h}; R=/Users/ueli/Documents/semio; G=$T/🗑️generated/RS84; S=/Users/ueli/semio-wave-sp/1206/RS84/f3b7b-scratch
cd $T/🧰️scripts/H403 || exit 1
rm -rf $G/ps-F3b7b; python3 ../precheck/conflicts.py queue.txt --proof-stage F3b7b --out $G/ps-F3b7b >/dev/null 2>&1 || exit 2
rm -rf $S; mkdir -p $S; cd $R; cp -c Cargo.toml Cargo.lock rust-toolchain.toml $S/
find 🧰️framework \( -name node_modules -o -name target \) -prune -o -type f -print0 | cpio -0 -pdm -l $S 2>/dev/null || { mkdir -p $S/🧰️framework; cp -cR 🧰️framework $S/; }
cd $G/ps-F3b7b/tree && find . -type f -print0 | while IFS= read -r -d '' f; do mkdir -p "$S/${f:h}"; rm -f "$S/$f"; cp "$f" "$S/$f"; done
python3 - <<P
import json,os
d=json.load(open("$G/ps-F3b7b/stage.json"))
for p in d.get("deletes",[]):
    f="$S/"+p
    if os.path.exists(f):os.remove(f)
print("deletes",len(d.get("deletes",[])))
P
cd $S; export CARGO_TARGET_DIR=/Users/ueli/semio-wave-sp/1206/RS84/f3b7b-target; CARGO=~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/cargo
for c in semio-plugin-instance-render semio-framework-value-retirement semio-framework-value-retained-clone semio-framework-value-control-contract; do echo "## cargo check -p $c"; $T/🧰️scripts/proof-slot.sh RS84 $CARGO check --offline -p $c --lib 2>&1 | tail -15 | cut -c1-250; done
