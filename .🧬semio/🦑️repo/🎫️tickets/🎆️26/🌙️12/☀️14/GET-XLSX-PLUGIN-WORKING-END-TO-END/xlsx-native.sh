#!/bin/zsh
# 🦀️ Fallback for a starved capacity gate: copies the stage files that differ over the synced overlay, then runs native Cargo there under resource-guard.sh (one job on this host, memory and disk floor) with a private target folder. Usage: xlsx-native.sh <name> <stage> <overlay> <cargo verb, or sync to copy only> <cargo arguments...>   Env: JOBS=2, OWN=<build folder name>, NO_SYNC=1 (use the overlay as it is), MIN_DISK_GIB=26, ABORT_DISK_GIB=20 (single targets: 21 and 18), plus any CARGO_ variable
set -u
here=${0:A:h}; root=/Users/ueli/Documents/semio; out="$here/🗑️generated"
name=$1; stage=$2; overlay=$3; verb=$4; shift 4
[ -f "$overlay.sync.json" ] || { echo "no synced overlay at $overlay"; exit 2; }
if pgrep -f "[r]epo cargo .*$overlay" > /dev/null; then echo "another build uses $overlay"; exit 2; fi
$root/.venv/bin/python -I - "$stage" "$overlay" <<'PY' || exit 2
import json, os, sys
stage, overlay = sys.argv[1:3]
if os.environ.get("NO_SYNC") == "1":
    print("overlay used as it is")
    sys.exit(0)
count = 0
for folder, _, names in os.walk(f"{stage}/tree"):
    for name in names:
        source = os.path.join(folder, name)
        target = os.path.join(overlay, os.path.relpath(source, f"{stage}/tree"))
        data = open(source, "rb").read()
        if os.path.exists(target) and open(target, "rb").read() == data:
            continue
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with open(target + ".new", "wb") as file:
            file.write(data)
        os.replace(target + ".new", target)
        count += 1
for path in json.load(open(f"{stage}/stage.json", encoding="utf-8")).get("deletes", []):
    if os.path.lexists(f"{overlay}/{path}"):
        os.remove(f"{overlay}/{path}")
        count += 1
print(f"{count} overlay file(s) changed")
PY
tools=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin; own=$root/.cache/b/tmp/${OWN:-xlsx-native}
export PATH="$tools:$PATH" CARGO_HOME=$root/.cache/b/tmp/xlsx-cargo-home CARGO_BUILD_RUSTC=$tools/rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$own/target CARGO_BUILD_BUILD_DIR=$own/build SEMIO_LANGUAGE=en SEMIO_WORKSPACE_ROOT=$root
[ "$verb" = sync ] && exit 0
echo "SUITE $name START $(date +%T) native" | tee -a "$out/laws-status.txt"
cd "$overlay/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx" || exit 2
SLOTS=${SLOTS:-1} MIN_DISK_GIB=${MIN_DISK_GIB:-26} MIN_MEM_PCT=30 ABORT_DISK_GIB=${ABORT_DISK_GIB:-20} "$here/resource-guard.sh" $tools/cargo $verb -j ${JOBS:-2} --locked --offline "$@" > "$out/laws-$name.log" 2>&1
code=$?
echo "SUITE $name EXIT $code $(date +%T)" | tee -a "$out/laws-status.txt"
exit $code
