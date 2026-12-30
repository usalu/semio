#!/bin/sh
# Prints the commands of a release attempt against ~/norm-frozen. It runs nothing.
# See release-plan-2026-12-23.md, "Release from ~/norm-frozen while live does not compile".
cat <<'PLAN'
F="$HOME/norm-frozen"; L="$HOME/Documents/semio"; T="$L/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
export SEMIO_OFFLOAD=never SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_FLEET_FETCH=off SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off

## A. wasm32 release check of the five components (from live, sources in F; after the norm runs; df -g at least 30)
cd "$L"
for p in semio-hub-norm semio-hub-norm-energy semio-hub-norm-eurocode semio-hub-norm-eurocode-materials semio-hub-norm-eurocode-structural; do
  repo capacity run --memory=3200 --cpu=4 -- repo cargo --store=shared --configuration=release --parallelism=3 --language=en -- check --release --target wasm32-wasip2 --locked --lib --manifest-path "$F/🌎️hub/Cargo.toml" -p "$p" || break
done

## B. full release with F as repository root (owner decisions first; every step unproven)
# 1 owner: retire p871e8, compact .cache/b/d; df -g at least 50
# 2 cd "$F" && git init -q            (a repository of the copy only; graph membership reads git ls-files)
# 3 copy "$(readlink "$L/node_modules")" to "$F/node_modules" without .bin rewrites, then turn each of its absolute links into "$L/..." into a relative link into F; verify: no link resolves outside F
# 4 test ! -e "$F/.cache/f/machine.json"   (no replica identity: nothing is published)
export SEMIO_WORKSPACE_ROOT="$F" REPO_ROOT="$F"
cd "$F"
GIT_CEILING_DIRECTORIES="$HOME" git apply "$T/release-scope.patch" "$T/release-job-graph-font-assets.patch"
bun "$F/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/release-redescribe.ts" norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural --go
repo --language=en --workers=off run @semio-tech/semio-tech-play:accept-release-norm-scope --configuration=release --parallel=1
PLAN
