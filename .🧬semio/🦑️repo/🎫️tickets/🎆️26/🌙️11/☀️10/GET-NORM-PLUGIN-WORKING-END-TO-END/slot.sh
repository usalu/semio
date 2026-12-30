#!/bin/sh
# The one booked slot of queue-fields, ordering and lane-wait-lends: all of it in a fresh clone of live, live is only read.
# usage: sh slot.sh prepare|bun|rust|lane (prepare makes the clone anew, the other stages run in it)
set -u
live=/Users/ueli/Documents/semio
scratch=/private/tmp/claude-501/s/630522798485/scratchpad
clone=$scratch/slot
here=$(cd "$(dirname "$0")" && pwd)
export SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_FLEET_FETCH=off SEMIO_TEST_PYTHON_BINARY=$live/.venv/bin/python3
stage=${1:?prepare|bun|rust|lane}
if [ "$stage" = prepare ]; then
[ ! -d "$clone" ] || chmod -R -P u+w "$clone" || exit 1
rm -rf "$clone" && mkdir -p "$clone" || exit 1
for tree in 🧰️framework node_modules .cargo; do cp -cRH "$live/$tree" "$clone/$tree" || exit 1; done
chmod -R -P u+w "$clone" || exit 1
for file in 📋️project.json package.json bunfig.toml rust-toolchain.toml Cargo.lock; do cp "$live/$file" "$clone/$file" || exit 1; done
find "$live" -maxdepth 1 -name 'tsconfig*.json' -exec cp {} "$clone/" \;
cp "$scratch/unify/manifest.toml" "$clone/Cargo.toml" || exit 1
/usr/bin/python3 -I - "$clone" "$live" <<'PY' || exit 1
import os,sys
root=os.path.realpath(sys.argv[1]);live=os.path.realpath(sys.argv[2]);removed=repointed=0
for directory,folders,files in os.walk(root):
    for name in folders+files:
        path=os.path.join(directory,name)
        if not os.path.islink(path) or os.path.realpath(path).startswith(root+os.sep): continue
        twin=os.path.join(root,os.path.relpath(os.path.realpath(path),live));os.unlink(path)
        if twin.startswith(root+os.sep) and os.path.exists(twin): os.symlink(os.path.relpath(twin,directory),path);repointed+=1
        else: removed+=1
print("links into the live tree: repointed into the clone",repointed,"removed",removed)
PY
cd "$clone" || exit 1
for patch in queue-fields ordering lane-wait-lends; do git apply "$here/$patch.patch" || { echo "does not apply: $patch"; exit 1; }; echo "applied $patch"; done
exit 0
fi
cd "$clone" || exit 1
suites=$({ grep -rl 'from "bun:test"' "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity" --include='*.ts'; cat "$here"/queue-fields.patch "$here"/ordering.patch "$here"/lane-wait-lends.patch | sed -n 's#^+++ b/##p' | tr -d '\t' | grep '\.ts$' | while IFS= read -r file; do grep -q 'from "bun:test"' "$file" && echo "$file"; done; } | sort -u | sed 's#^#./#')
cargo() { (cd "$live" && repo cargo --store=shared --configuration=prototype -- test --no-fail-fast --manifest-path "$clone/Cargo.toml" "$@"); }
case $stage in
bun)
 echo "bun suites: $(echo "$suites" | grep -c .)"
 state=$(mktemp -d "${TMPDIR:-/tmp}/semio-slot-state.XXXXXX") || exit 1
 mkdir -p "$state/warden" && echo observe > "$state/warden/mode" || exit 1
 trap 'pid=$(sed -n "s/.*\"pid\":\([0-9]*\).*/\1/p" "$state/warden/lock.json" 2>/dev/null); [ -n "$pid" ] && ps eww -p "$pid" -o command= | grep -qF "$state" && kill -TERM "$pid"' EXIT
 echo "$suites" | (cd "$live" && repo capacity run --memory=600 -- /bin/sh -c 'cd "$1" && exec /usr/bin/env -u SEMIO_HOST_CAPACITY_GRANT -u SEMIO_HOST_CAPACITY_PLAN SEMIO_HOST_CAPACITY_DIRECTORY="$2" /usr/bin/xargs -n 20 ""$3"" test' slot "$clone" "$state" "$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/90987a*/bun)") ;;
rust)
 cargo -p semio-framework-repo-cargo-broker -p semio-framework-capacity-decision -p semio-framework-repo-compiler-scheduler -p semio-framework-process-owned-child ;;
lane)
 cargo -p semio-framework-capacity-ledger -p semio-framework-repo-command-build -p semio-framework-repo-cli --lib --bins -- lane_wait lent_memory rule_equals tree_walk children_are && sh "$here/killed-holder-growth.sh" ;;
esac
