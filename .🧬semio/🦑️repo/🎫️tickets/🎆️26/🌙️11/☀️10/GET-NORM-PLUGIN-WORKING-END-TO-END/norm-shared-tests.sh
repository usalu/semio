#!/bin/sh
# 🧩️ norm-shared-tests.sh [crate suffix…]: the tests of the shared norm crates in the frozen tree, one crate after another, each booked with SHARED_MEMORY (2700) MB.
# 🗒️ Queue line: `shared shared-tests` (norm-frozen-build.sh hands over). The crates are those of shared-tests-2026-12-23.md, the changed ones first; arguments replace the list.
# 🏷️ Names are suffixes of semio-s-plugin-norm-; `artifact-norm-contract` stands for semio-s-artifact-norm-contract. NORM_PRINT=1 only prints the commands.
set -u
here=$(cd "$(dirname "$0")" && pwd)
[ $# -gt 0 ] || set -- compliance-core compliance compliance-tests mechanics structural-scene structural-scene-foundation structural-scene-case-kit app-surface-viewport3d app-surface-panels app-surface-live-editor app-surface-live-editor-tests app-surface-visual-chrome structural-scene-meshing design-case artifact-norm-contract app-surface-edit-rules app-surface-outliner app-surface app-surface-shell-hooks app-surface-entity-editing app-surface-interaction-topology app-surface-foundation app-surface-live-core app-surface-panels-inspection i18n-census app-surface-themes inspector-forms mechanics-applied results-config viewport-config
plugin="$HOME/norm-frozen/✏️s/🔌️plugins/📕️norm"
manifest="$plugin/Cargo.toml"
[ -f "$manifest" ] || { echo "no frozen tree: $manifest" >&2; exit 2; }
memory=${SHARED_MEMORY:-2700}
[ -n "${NORM_PRINT:-}" ] || python3 -I -B "$here/norm-shared-sync.py" --rs | sed "s/^/[norm-shared] /"
cd "$here/../../../../../../.."
export SEMIO_OFFLOAD="${NORM_OFFLOAD:-never}" SEMIO_OFFLOAD_FLEET_FIRST="${NORM_FLEET_FIRST:-off}"
parallelism=$(cat "$here/norm-queue.txt.parallelism" 2>/dev/null || echo 1)
cargo_repo() { width=$1; shift; repo cargo --store=shared --configuration=prototype --parallelism="$width" --language=en -- "$@"; }
if [ -z "${NORM_PRINT:-}" ]; then
  sh "$here/ensure-store-mounted.sh"
  locked() { cargo_repo 1 metadata --offline --locked --format-version 1 --manifest-path "$manifest" 2>&1 >/dev/null; }
  if ! reason=$(locked); then
    cargo_repo 1 update --workspace --offline --manifest-path "$manifest" || true
    reason=$(locked) || { printf '%s\n' "$reason" >&2; echo "the lock of the norm plugin does not fit the frozen state" >&2; exit 2; }
  fi
  trap 'find .cache/b/r/m/u/l -maxdepth 7 -type d -name fingerprint -exec sh -c "for d; do touch \"\$d/semio-used\"; done" _ {} + 2>/dev/null || true' EXIT
fi
work=$(mktemp -d); failed=0
for suffix in "$@"; do
  case $suffix in artifact-*) crate=semio-s-$suffix ;; *) crate=semio-s-plugin-norm-$suffix ;; esac
  folder=$(grep -rlx --include=Cargo.toml "name = \"$crate\"" "$plugin" | head -1)
  [ -n "$folder" ] || { echo "[shared-tests] $crate: not in the frozen tree"; failed=$((failed+1)); continue; }
  features=; grep -q '^semio-framework-value[ .=]' "$folder" && features="--features semio-framework-value/testkit"
  if [ -n "${NORM_PRINT:-}" ]; then echo "$memory $parallelism test -p $crate --all-targets --no-fail-fast --locked $features"; continue; fi
  echo "[shared-tests] $crate: start $(date +%T)"
  { code=0; repo capacity run --memory="$memory" --cpu=4 -- repo cargo --store=shared --configuration=prototype --parallelism="$parallelism" --language=en -- test --manifest-path "$manifest" -p "$crate" --all-targets --no-fail-fast --locked $features || code=$?; echo "$code" > "$work/code"; } 2>&1 | tee "$work/log"
  code=$(cat "$work/code"); [ "$code" -eq 0 ] || failed=$((failed+1))
  LC_ALL=C awk -v c="$crate" -v x="$code" '/^test result:/ { p += $4; f += $6; i += $8 } END { printf "[shared-tests] %s: exit %d, %d passed, %d failed, %d ignored\n", c, x, p, f, i }' "$work/log" | tee -a "$work/summary"
done
[ -n "${NORM_PRINT:-}" ] || cat "$work/summary" 2>/dev/null
rm -rf "$work"
[ "$failed" -eq 0 ]
