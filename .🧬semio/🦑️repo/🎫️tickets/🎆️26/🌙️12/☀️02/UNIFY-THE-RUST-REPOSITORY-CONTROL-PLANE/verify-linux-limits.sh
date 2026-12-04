#!/bin/sh
set -eu

binary=$1
checkout=$2
paths=${3:-"$checkout/limits-probe-paths"}
root=$(mktemp -d "${4:-${TMPDIR:-/tmp}}/limits.XXXXXXXX")
watch_pid=
cleanup() {
  if [ -n "$watch_pid" ]; then kill -TERM "$watch_pid" 2>/dev/null || true; fi
  rm -rf "$root"
}
trap cleanup EXIT
modules=🧰️framework/🛍️products/🦑️repo/🔨️modules
for path in   "$modules/🚀️launcher/🗂️registry/🔣️.json"   "$modules/📚️library/🏗️build/🚧️limits/🔣️.json"   $(cat "$paths")
do
  mkdir -p "$root/$(dirname "$path")"
  cp "$checkout/$path" "$root/$path"
done

printf '%s\n' '{"workspaces":[]}' > "$root/package.json"
printf '%s\n' '{}' > "$root/📋️project.json"
mkdir -p "$root/crate/src" "$root/store/v1/origins/linux-probe/segments" "$root/.cache/f"
printf '%s\n' '[package]' 'name = "limits-linux"' 'version = "0.1.0"'   '[package.metadata.semio.rust-source-boundary]' 'maxActiveLines = 4' '[dependencies]' 'missing = "1"' > "$root/crate/Cargo.toml"
printf '%s\n' 'version = 4' '[[package]]' 'name = "limits-linux"' 'version = "0.1.0"' > "$root/crate/Cargo.lock"
printf '%s\n' '#[cfg(unix)]' 'mod linux;' 'fn f() { dbg!(2); }' > "$root/crate/src/lib.rs"
printf '%s\n' 'pub const ONE: u8 = 1;' 'pub const TWO: u8 = 2;' > "$root/crate/src/linux.rs"
printf '{"originId":"linux-probe","storeRoot":"%s/store"}\n' "$root" > "$root/.cache/f/machine.json"
export SEMIO_FLEET_STORE_ROOT="$root/store" SEMIO_WORKSPACE_ROOT="$root" SEMIO_LANGUAGE=de

status=0
"$binary" --repo "$root" limits crate --json > "$root/report.json" 2> "$root/report-progress" || status=$?
test "$status" = 1
for fact in '"kind":"crate"' '"kind":"lock"' '"kind":"debug"' '"manifests":1'; do
  grep -Fq "$fact" "$root/report.json"
done
test "$(wc -l < "$root/report.json")" -eq 1
grep -Fq 'physische Quellpfade' "$root/report-progress"

journal="$root/store/v1/origins/linux-probe/segments/000000000001.jsonl"
published="$root/store/v1/origins/linux-probe/limits.json"
now=$(date +%s)
printf '{"hlc":"%s-0-linux-probe","path":"crate/src/expired.rs"}\n' "$((now*1000-8000))" > "$journal"
"$binary" --repo "$root" limits --watch > "$root/watch.log" 2>&1 &
watch_pid=$!
tries=0
while ! grep -Fq 'linux-probe' "$root/watch.log"; do
  kill -0 "$watch_pid"
  tries=$((tries+1))
  test "$tries" -le 15
  sleep 1
done
printf '{"hlc":"%s-0-linux-probe","path":"crate/src/lib.rs"}' "$((now*1000-8000))" >> "$journal"
sleep 3
test ! -e "$published"
printf '\n' >> "$journal"
tries=0
while [ ! -f "$published" ]; do
  kill -0 "$watch_pid"
  tries=$((tries+1))
  test "$tries" -le 15
  sleep 1
done
grep -Fq '"origin":"linux-probe"' "$published"
grep -Fq '"paths":1' "$published"
grep -Fq '"kind":"debug"' "$published"
kill -TERM "$watch_pid"
wait "$watch_pid"
watch_pid=
grep -Fq 'DARÜBER' "$root/watch.log"
printf 'SEMIO_NATIVE_LIMITS_WATCH_PASS kernel=%s\n' "$(uname -s)"
