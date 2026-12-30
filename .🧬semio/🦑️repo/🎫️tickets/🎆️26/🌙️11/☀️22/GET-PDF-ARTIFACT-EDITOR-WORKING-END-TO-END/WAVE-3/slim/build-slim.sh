#!/bin/sh
# 🧱️ Links, stages and attributes the slim stdio-pdf component from the live tree. It takes no lock itself: sh "$T/gate-run.sh" <log name> sh "$T/WAVE-3/slim/build-slim.sh". Needs slim-rust.patch and slim-ts.patch applied and the products image mounted. The second link keeps function names and reuses every library of the first.
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; T="$(CDPATH= cd -- "$here/../.." && pwd)"
cd "$T/../../../../../../.." || exit 1
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}" SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_BUILD_BUDGET_MS=0 CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
export CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected
package=semio-hub-stdio-pdf-1-7-editor-prototype-component; work="$T/🗑️generated/wasm-pdf"; mkdir -p "$work"
for manifest in Cargo.toml "🧰️framework/Cargo.toml" "🌎️hub/Cargo.toml" "✏️s/Cargo.toml" "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml"; do
  echo "=== lock $manifest"
  repo cargo --store=shared --configuration=prototype -- metadata --locked --format-version 1 --manifest-path "$manifest" >/dev/null 2>&1 || repo cargo --store=shared --configuration=prototype -- update --workspace --offline --manifest-path "$manifest" || exit 1
done
df -h "$HOME/.l/3f08/x/p-16c1dec9/m" | tail -1
link() {
  capture="$work/$1.json"; subcommand="$2"; shift 2; echo "=== $subcommand $package $*"
  repo capacity run --memory="${PDF_BUILD_MEGABYTES:-5120}" --cpu=3 --jobs=3 -- repo cargo --store=shared --configuration=prototype --parallelism=3 --capture="$capture" -- "$subcommand" --manifest-path "🌎️hub/Cargo.toml" -p "$package" --lib --target wasm32-wasip2 "$@"
}
link slim build --keep-going || exit 1
repo capacity run --memory=5120 -- repo tools exec --light bun -- "$here/stage-slim.ts" stage "$work/slim.json" || exit 2
link slim-names rustc -- -C strip=debuginfo || exit 3
repo tools exec --light bun -- "$here/stage-slim.ts" linked "$work/slim-names.json" "$work/slim-names.wasm" || exit 4
python3 "$here/attribute-names.py" "$work/slim-names.wasm" > "$work/slim-attribution.txt" || exit 5
head -45 "$work/slim-attribution.txt"
