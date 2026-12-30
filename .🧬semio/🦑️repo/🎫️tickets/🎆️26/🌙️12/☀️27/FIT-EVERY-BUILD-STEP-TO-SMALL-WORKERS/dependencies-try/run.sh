#!/bin/zsh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# only after the main session's yes, on a quiet hub, through hub-slot.py
set -eu
repo_root=/Users/ueli/Documents/semio; T="$repo_root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; here="$T/dependencies-try"
out="$T/🗑️generated/dependencies-try"; folder="$HOME/.local/share/semio/dependencies-try"; from="$HOME/.local/share/semio/dependencies-frees-itself-stage"
D="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies"
mkdir -p "$out"; cd "$repo_root"
bun "$here/dry-start.ts" | tee "$out/dry-start.txt"
bun "$here/sweep-list.ts" | tee "$out/sweep-list.txt"
# the driver never calls the sandbox harness: the list is information, and the before/after of the mounted images shows that nothing was detached
snapshot() { hdiutil info | grep "image-path\|/dev/disk" ; for f in .cache/b/d/fixed.dir .cache/b/d/image.json .cache/b/d/m/pointer/*; do shasum -a 256 "$f"; stat -f "%i %m %N" "$f"; done; ls .cache/b/d/m/j; }
[ -e "$folder" ] && { echo "STOP: $folder exists already"; exit 2; }
snapshot > "$out/before.txt"
mkdir -p "$folder/m"; hdiutil create -size 2g -type SPARSE -fs APFS -volname dependencies-try "$folder/volume" >/dev/null
hdiutil attach -nobrowse -mountpoint "$folder/m" "$folder/volume.sparseimage" >/dev/null
take_away() { device=$(hdiutil info | awk -v image="$folder/volume.sparseimage" '/^image-path/{mine=index($0,image)>0} mine && /^\/dev\/disk/{print $1; exit}'); [ -n "$device" ] && hdiutil detach "$device" && rm -f "$folder/volume.sparseimage" && rmdir "$folder/m" "$folder"; snapshot > "$out/after.txt"; diff "$out/before.txt" "$out/after.txt" > "$out/difference.txt" || true; cat "$out/difference.txt"; }
trap take_away EXIT
code="$folder/m/code"
python3 -I "$here/mirror.py" "$repo_root" "$from" "$here/driver.test.ts" "$D/🫧️self-free/🧪️tests/🧪️try.test.ts" "$code"
cd "$code"
SEMIO_TRY_MOUNT="$folder/m" python3 -I "$repo_root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/bounded.py" --memory=2048 --minutes=30 -- bun test --timeout=1500000 "./$D/🫧️self-free/🧪️tests/🧪️try.test.ts" 2>&1 | tee "$out/try.log"
cd "$repo_root"
