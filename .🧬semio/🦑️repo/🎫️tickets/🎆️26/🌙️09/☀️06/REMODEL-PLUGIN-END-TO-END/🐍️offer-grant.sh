#!/bin/sh
# 🎚️ Offers the Rust and JSON files of the memory grant to the frozen build copy ~/.rb/rm: clean files from the live tree, the event dispatch as the frozen file plus its one grant line. Keeps them only if the remodel editor still compiles (SEMIO_REMODEL_GOOD=1), then runs the decoding and merge laws and checks the other crates that hold a changed file. The trace memory law and the remodel composition of the Hub belong to no workspace this build can select.
# Usage (repo root): sh <this file>    (exit 0 = kept and all checks green, 1 = put back, 4 = kept but a later check failed)
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { mkdir -p "$ticket/🗑️generated"; SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$ticket/🗑️generated/build.lock" sh "$0" "$@"; }
export SEMIO_REMODEL_GOOD=1
. "$ticket/🐍️frozen-framework.sh"
work=$(mktemp -d "$PWD/$ticket/🗑️generated/offer-grant.XXXXXX") || exit 3
modules="🧰️framework/🛍️products/💻️os/🔨️modules"
trace="🧰️framework/🔨️modules/⏱️trace"
dispatch="$modules/🔌️plugin/⚛️reactor/🔄️turn/📨️event-dispatch/🦀️.rs"
cat > "$work/files" <<LIST
🌎️hub/🧩️compositions/📸️remodel/🦀️.rs
$trace/🦀️.rs
$trace/🧮️memory/🦀️.rs
$trace/🧮️memory/🧬️schema/🔣️.json
$trace/🧮️memory/🧪️tests/🔬️memory/🦀️.rs
$trace/🧮️memory/🎚️grant/🧫️fixtures/🔣️.json
$trace/🧮️memory/🎚️grant/🧫️fixtures/🪢️wire.json
$trace/🧮️memory/🎚️grant/🧬️schema/🔣️.json
🧰️framework/🔨️modules/🎠️kernel/📥️events/🧪️tests/🧬️.json
🧰️framework/🔨️modules/🎠️kernel/🪪️identity/🦀️.rs
🧰️framework/🔨️modules/🧬️schema/📽️projection/🎟️rows-h-t/🦀️.rs
$dispatch
$modules/🔌️plugin/⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs
$modules/🔌️plugin/⚛️reactor/🧬️wit-bridge/🧪️tests/🦀️.rs
$modules/🔌️plugin/🏗️builder/📜️registration/🦀️.rs
$modules/🔌️plugin/🏗️builder/📜️registration/🧪️tests/🦀️.rs
$modules/🔌️plugin/🖥️host/🔁️poll/📥️events/🦀️.rs
$modules/🔌️plugin/🧪️tests/📦️units/🧪️registration.json
$modules/🔌️plugin/🧪️tests/📦️units/🧬️registration.json
$modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🧩️instances/🦀️.rs
$modules/🌉️mcp/🏠️workspace/🔖️plugin-binding-and-activation/🦀️.rs
LIST
while IFS= read -r file; do
  mkdir -p "$work/new/$(dirname "$file")" "$work/old/$(dirname "$file")"
  [ ! -f "$frozen/$file" ] || cp "$frozen/$file" "$work/old/$file"
  cp "$file" "$work/new/$file" || exit 2
done < "$work/files"
python3 -I - "$frozen/$dispatch" "$work/new/$dispatch" <<'PY' || exit 2
import sys
source = open(sys.argv[1], "rb").read().decode()
line = "                    semio_framework_trace::grant_guest_linear_memory(quotas.memory_bytes);"
anchor = "                    semio_plugin_reactor_core::admit_package_assets(assets);"
if "grant_guest_linear_memory" not in source:
    assert source.count(anchor) == 1
    newline = "\r\n" if anchor + "\r\n" in source else "\n"
    source = source.replace(anchor, anchor + newline + line)
open(sys.argv[2], "wb").write(source.encode())
PY
restore() {
  while IFS= read -r file; do
    if [ -f "$work/old/$file" ]; then cp "$work/old/$file" "$frozen/$file"; touch "$frozen/$file"; else rm -f "$frozen/$file"; fi
  done < "$work/files"
  rm -rf "$work"
}
trap 'restore; exit 130' INT TERM HUP
while IFS= read -r file; do mkdir -p "$frozen/$(dirname "$file")"; cp "$work/new/$file" "$frozen/$file"; touch "$frozen/$file"; done < "$work/files"
run() {
  CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off sh "$ticket/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' "$@"
}
remodel="$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml"
if ! run test -Z feature-unification --manifest-path "$remodel" -p semio-s-artifact-remodel-remodeling --test editor --no-run; then restore; echo "offer-grant: the editor does not compile, files put back"; exit 1; fi
rm -rf "$work"; trap - INT TERM HUP
echo "offer-grant: editor compiles, files kept"
failed=0
# The crates outside the editor's workspace are members of the frozen root workspace; its lock is put back afterwards, so the tested copy keeps it.
lock=$(mktemp "$PWD/$ticket/🗑️generated/lock.XXXXXX") && cp "$frozen/Cargo.lock" "$lock" || exit 4
root="$frozen/Cargo.toml"
run test --manifest-path "$root" -p semio-plugin-reactor-wit-bridge --lib -- granted_memory || failed=4
run test --manifest-path "$root" -p semio-plugin-registration --lib || failed=4
run check --manifest-path "$root" --keep-going -p semio-framework-schema -p semio-plugin-host -p semio-os-mcp || failed=4
cp "$lock" "$frozen/Cargo.lock"; rm -f "$lock"
echo "offer-grant: checks exit $failed"
exit $failed
