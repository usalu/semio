#!/bin/sh
# Check --lib every energy artifact crate of editor-check-order.txt, then the EPW extension, in a writable clone of the sealed energy build tree (energy-tree.md). Run from the live repository root: editor-tree-check.sh <digest-folder>.
set -u
T=$(cd "$(dirname "$0")" && pwd)
LIVE=$(pwd)
SEAL="$HOME/.l/3f08/c/$1"
C="$HOME/.frz/energy-check-$1"
[ -e .cache/energy-goal/no-cargo ] && { echo paused; exit 3; }
[ -d "$C" ] || { cp -Rc "$SEAL" "$C" && chmod -R u+w "$C"; } || exit 1
echo cloned
P='✏️s/🔌️plugins/🔋️energy'
find "$C/$P" -name '*.rs' -print0 | xargs -0 perl -pi -e 's/\bsemio_os_kernel::pack::snapshot::ArtifactPack\b/pack::snapshot::ArtifactPack/g'
python3 -I "$T/editor-authority-merge.py" "$LIVE" "$C"
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_WORKSPACE_ROOT="$C" SEMIO_MACHINE_STATE_DIRECTORY="$LIVE/.cache" SEMIO_SOURCE_SNAPSHOT_ORIGIN="$LIVE" SEMIO_SOURCE_SNAPSHOT_DIGEST="$1"
J=${EDITOR_JOBS:-2}
set --
while IFS= read -r c; do set -- "$@" -p "$c"; done < "$T/editor-check-order.txt"
cd "$C" || exit 1
repo cargo --store=shared --configuration=prototype --parallelism="$J" -- check --manifest-path "$P/🗿️artifacts/🔋️model/Cargo.toml" "$@" --lib --keep-going --jobs "$J" > "$LIVE/.cache/energy-goal/editor-batch-check.log" 2>&1
echo artifact exit $?
[ -e "$LIVE/.cache/energy-goal/no-cargo" ] && { echo paused; exit 3; }
repo cargo --store=shared --configuration=prototype --parallelism="$J" -- check --manifest-path "$P/🧩️extensions/🌦️epw/Cargo.toml" -p semio-s-plugin-energy-epw --lib --keep-going --jobs "$J" > "$LIVE/.cache/energy-goal/editor-epw-check.log" 2>&1
echo epw exit $?
