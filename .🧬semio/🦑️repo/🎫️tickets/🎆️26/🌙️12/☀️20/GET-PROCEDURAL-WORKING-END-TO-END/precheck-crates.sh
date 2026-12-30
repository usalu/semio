#!/bin/bash
# 🔎️ Compiler pre-check before a seal: every crate a change touches, and every dependant, compiled to metadata (rustc, wasm32-wasip2, keep-going)
# against the finished libraries of an existing lane. Reads the source tree and the lane only; writes only <out>. Not a build and no link.
#
# Usage: [ROOT=<component package>] precheck-crates.sh <tree> <lane> <base capture> [<out>]
#   <tree>   the sources to check (a writable tree or a sealed capture)
#   <lane>   a lane of the same component that compiled its dependencies: .../m/u/l/<id> or a parked copy of it (needs no compiler image)
#   <base>   the capture that lane was built from; every .rs/.json/.toml that differs from it counts as changed
#   <out>    scratch folder for the metadata and one .err per failed crate (default ~/.l/3f08/precheck-out, removed first)
#   ROOT     default semio-hub-procedural-component (e.g. ROOT=semio-hub-architect-component)
# Duration: 307 crates took 3 minutes on this Mac with 3 jobs; comparing the trees adds 1 to 2 minutes. Memory: 2 GB.
# Exit 0 only when every crate compiled. A new or changed Cargo dependency that the lane never built shows as a missing library.
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"; root="$(cd "$ticket/../../../../../../.." && pwd)"
[ $# -ge 3 ] || { sed -n '2,13p' "$0"; exit 2; }
tree="$(cd "$1" && pwd)"; lane="$(cd "$2" && pwd)"; base="$(cd "$3" && pwd)"; out="${4:-$HOME/.l/3f08/precheck-out}"
case "$out" in "$HOME"/.l/3f08/*) ;; *) echo "<out> must lie under ~/.l/3f08/" >&2; exit 2 ;; esac
[ -d "$lane/wasm32-wasip2/prototype/build" ] || { echo "no compiled libraries in $lane" >&2; exit 2; }
if [ -d "$out" ]; then chmod -R u+w "$out"; rm -rf "${out:?}"; fi
changed=()
while IFS= read -r file; do changed+=("$file"); done < <(python3 -I - "$base" "$tree" <<'PY'
import os, sys
base, tree = sys.argv[1:3]
for top in ("🧰️framework", "✏️s", "🌎️hub"):
    for directory, names, files in os.walk(os.path.join(tree, top)):
        names[:] = [name for name in names if name not in ("node_modules", "target", ".cache", "🗑️generated", "__pycache__")]
        for file in files:
            path = os.path.join(directory, file)
            if not file.endswith((".rs", ".json", ".toml")) or os.path.islink(path):
                continue
            old = os.path.join(base, os.path.relpath(path, tree))
            if not os.path.exists(old) or open(path, "rb").read() != open(old, "rb").read():
                print(os.path.relpath(path, tree))
PY
)
echo "${#changed[@]} changed file(s) against ${base##*/}"
log="$out.log"
(cd "$root" && repo capacity run --memory="${MEM:-2048}" --cpu=4 -- python3 "$ticket/interim-rustc-check.py" "$tree" "$lane" "$out" ${changed[@]+"${changed[@]}"}) > "$log" 2>&1 || true
grep -E '^(FAILED|DONE)|crates in the component' "$log" || { tail -5 "$log"; exit 1; }
grep -qE "^DONE \{('ok': [0-9]+)?\} " "$log"
