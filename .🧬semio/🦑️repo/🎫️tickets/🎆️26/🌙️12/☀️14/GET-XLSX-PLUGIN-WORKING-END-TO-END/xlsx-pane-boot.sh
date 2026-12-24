#!/bin/zsh
# 🚀 Boots the standalone XLSX pane (stdio-xlsx, port 6272) with native tools only: optional catalog, stdio and office component cargo builds (XLSX runs in the office component, so both rebuild by default; Cargo makes an unchanged one a no-op), publish, support, activate, serve, optional journey. Cargo builds run through the admitted `repo cargo` path, other heavy steps under resource-guard.sh; logs and status go to 🗑️generated/pane/.
# STAGE=<stage dir> serves the sources of that stage from its `repo stage` overlay (run `repo stage typecheck <stage>` first) and builds no component: STDIO_WASM and OFFICE_WASM must name components built from the Rust sources that match the stage.
# OVERLAY=<dir> (with STAGE) serves that already synced overlay instead of the one `repo stage` keeps for the stage.
# XLSX_PANE_CATALOG=<dir> reads a kept plugin catalog instead of the live generated one (which is empty while the committed descriptors are stale).
# FOREGROUND=1 keeps the server a child of this script (under `repo capacity run`, which the host memory warden requires).
# NO_SERVE=1 stops after activation, for a server started by pane-serve.sh in a terminal.
# SERVE_ONLY=1 only restarts the server on what an earlier boot published.
# Usage: zsh xlsx-pane-boot.sh   Env: SERVE_ONLY=1, XLSX_PANE_CATALOG=<dir>, STAGE=<dir>, OVERLAY=<dir>, STDIO_WASM=, OFFICE_WASM=, DRY=1 (print steps only), SKIP_STDIO=1 / SKIP_OFFICE=1 (reuse that built component), GUARD_SLOTS=2, REGEN_CATALOG=1, ENGINES=1, JOURNEY=1, JOBS=2, PORT=6272
emulate -L zsh
setopt pipefail

T=${0:A:h}
R=/Users/ueli/Documents/semio
PRIOR=$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR
G=$T/🗑️generated/pane
BUN=$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
CAT=${XLSX_PANE_CATALOG:-$R/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated}
HUB=$R/🌎️hub
# PANE_ROOT=<copy> publishes and activates with scripts and modules of that copy only (copies of the four pane scripts lie in $PANE_ROOT/.xlsx-pane)
SCRIPTS_ROOT=${PANE_ROOT:-$R}
SUPPORT_SCRIPT=${PANE_ROOT:+$PANE_ROOT/.xlsx-pane/claude-pane-support.ts} PUBLISH_SCRIPT=${PANE_ROOT:+$PANE_ROOT/.xlsx-pane/claude-pane-publish.ts} SESSION_SCRIPT=${PANE_ROOT:+$PANE_ROOT/.xlsx-pane/pane-session.ts} ACTIVATE_SCRIPT=${PANE_ROOT:+$PANE_ROOT/.xlsx-pane/pane-activate.ts}
PORT=${PORT:-6272}
JOBS=${JOBS:-2}
DRY=${DRY:-0}
HUBCRATE=$HUB/🧩️compositions/🗄️stdio/📦️packages/🦀️rust
STATUS=$G/boot.status
mkdir -p "$G"
STAGE=${STAGE:-}
OVERLAY=${OVERLAY:-}
SERVE_ROOT=$R

say() { print -r -- "$(date +%H:%M:%S) $*" | tee -a "$STATUS"; }

# step <name> <cmd...>: one logged command, log in $G/<name>.log
step() {
  local name=$1; shift
  say "$name: start"
  if [ "$DRY" = 1 ]; then say "$name: DRY $*"; return 0; fi
  "$@" > "$G/$name.log" 2>&1
  local code=$?
  say "$name: exit $code"
  return $code
}

# heavy <name> <cmd...>: same, admitted by resource-guard.sh (one job, disk >= 30 GiB, memory >= 30% free)
heavy() {
  local name=$1; shift
  step "$name" env SLOTS=${GUARD_SLOTS:-2} MIN_DISK_GIB=${MIN_DISK_GIB:-30} MIN_MEM_PCT=30 ABORT_DISK_GIB=7 "$T/resource-guard.sh" "$@"
}

preflight() {
  local miss=0 f
  for f in "$BUN" "$T/resource-guard.sh" "$PRIOR/claude-pane-generate.ts" "$PRIOR/claude-pane-publish.ts" "$PRIOR/claude-pane-support.ts" "$T/pane-activate.ts" "$T/xlsx-window-model-journey.ts" "$HUB/Cargo.toml" "$CAT/🎠️playgrounds.json"; do
    [ -e "$f" ] || { say "preflight: missing $f"; miss=1; }
  done
  local disk free
  disk=$(df -g "$R" | tail -1 | awk '{print $4}')
  free=$(memory_pressure | tail -1 | grep -oE '[0-9]+')
  say "preflight: disk ${disk:-?} GiB free, memory ${free:-?}% free"
  [ "${disk:-0}" -ge ${MIN_DISK_GIB:-30} ] || { say "preflight: needs ${MIN_DISK_GIB:-30} GiB free disk"; miss=1; }
  [ "${free:-0}" -ge 30 ] || { say "preflight: needs 30% free memory"; miss=1; }
  if lsof -nP -iTCP:"$PORT" -sTCP:LISTEN >/dev/null 2>&1; then
    say "preflight: port $PORT already listens; stop that process (lsof -nP -iTCP:$PORT -sTCP:LISTEN) and rerun"
    miss=1
  fi
  return $miss
}

# stage_root: the overlay of $STAGE; refused unless it holds every staged file and both components are named
stage_root() {
  local f stale=0
  [ -f "$STDIO_WASM" ] && [ -f "$OFFICE_WASM" ] || { say "stage: set STDIO_WASM and OFFICE_WASM to components built from the Rust sources of $STAGE"; return 1; }
  if [ -n "$OVERLAY" ]; then SERVE_ROOT=${OVERLAY:A}; else SERVE_ROOT=$(cd "$R" && "$BUN" "$T/xlsx-stage-overlay.ts" "${STAGE:A}") || return 1; fi
  [ -d "$SERVE_ROOT" ] || { say "stage: no overlay at $SERVE_ROOT; run: repo stage typecheck ${STAGE:A}"; return 1; }
  while IFS= read -r -d '' f; do
    cmp -s "$STAGE/tree/$f" "$SERVE_ROOT/$f" && continue
    case "$f" in
      (*.rs|*/Cargo.toml|*/Cargo.lock) say "stage: WARNING Rust source differs, the served components may be older than the stage: $f" ;;
      (*/🧪️tests/*) say "stage: WARNING a test file the pane does not serve differs: $f" ;;
      (*) say "stage: overlay differs from the stage at $f"; stale=1 ;;
    esac
  done < <(cd "$STAGE/tree" && find . -type f -print0)
  [ $stale = 0 ] || return 1
  SKIP_STDIO=1
  SKIP_OFFICE=1
  say "stage: serving $SERVE_ROOT"
  [ -z "${XLSX_PANE_CATALOG:-}" ] || [ "$DRY" = 1 ] || [ "$XLSX_PANE_CATALOG" -ef "$SERVE_ROOT/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" ] || { cp -R "${XLSX_PANE_CATALOG:A}/." "$SERVE_ROOT/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/" && say "stage: kept catalog copied into the overlay's generated catalog"; } || return 1
}

# frozen_root: OVERLAY without STAGE is served as it is (a frozen copy), with both components named and no build
frozen_root() {
  [ -f "$STDIO_WASM" ] && [ -f "$OFFICE_WASM" ] || { say "frozen copy: set STDIO_WASM and OFFICE_WASM"; return 1; }
  SERVE_ROOT=${OVERLAY:A}
  [ -d "$SERVE_ROOT" ] || { say "frozen copy: none at $SERVE_ROOT"; return 1; }
  SKIP_STDIO=1
  SKIP_OFFICE=1
  [ -z "${XLSX_PANE_CATALOG:-}" ] || [ "$DRY" = 1 ] || [ "$XLSX_PANE_CATALOG" -ef "$SERVE_ROOT/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" ] || { cp -R "${XLSX_PANE_CATALOG:A}/." "$SERVE_ROOT/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/" && say "frozen copy: kept catalog copied into its generated catalog"; } || return 1
  say "frozen copy: serving $SERVE_ROOT"
}

# cargo_component <package>: admitted (`--configuration=prototype` builds the dev profile and refuses `--profile`, so the wasm-prototype settings are `profile.dev` overrides) wasm32-wasip2 prototype build of one component through `repo cargo` (host-capacity admission queues behind other builds and holds the door for oversized units; no raw rustc overrides), at most 3 tries; the capture JSON names the store target dir
cargo_component() {
  local pkg=$1 tries=0 code=1
  while [ $code -ne 0 ] && [ $tries -lt 3 ]; do
    tries=$((tries + 1))
    ( cd "$HUBCRATE" && step "cargo-$pkg-$tries" repo cargo --parallelism="$JOBS" --store=shared --configuration=prototype --language=en --capture="$G/capture-$pkg.json" -- build -p "$pkg" --lib --target wasm32-wasip2 \
        --config 'profile.dev.opt-level="s"' \
        --config 'profile.dev.codegen-units=16' --config 'profile.dev.lto="off"' \
        --config 'profile.dev.incremental=false' --config 'profile.dev.debug=0' \
        --config 'profile.dev.strip="symbols"' )
    code=$?
    [ $code -eq 0 ] || sleep 120
  done
  return $code
}

# find_wasm <file name>: the built component in the store's target dir (capture JSON first, then a search under the repo cache)
find_wasm() {
  local name=$1 hit="" cap
  for cap in "$G"/capture-*.json; do
    [ -f "$cap" ] || continue
    local dir
    dir=$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(d.get("target") or d.get("targetDir") or "")' "$cap" 2>/dev/null)
    [ -n "$dir" ] && [ -f "$dir/wasm32-wasip2/debug/$name" ] && { hit="$dir/wasm32-wasip2/debug/$name"; break; }
  done
  [ -n "$hit" ] || hit=$(find "$R/.cache" -path "*wasm32-wasip2/debug/$name" -type f -print0 2>/dev/null | xargs -0 ls -t 2>/dev/null | head -1)
  print -r -- "$hit"
}

serve() {
  local data=${S_DATA_DIR:-$T/🗑️generated/d} pid i=0 config="✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🏗️builder/🌐️vite/🟦️.ts" cache="$SERVE_ROOT/.cache/b/p/m/vite/state/stdio-xlsx-react-prototype${STAGE:+-stage}${OVERLAY:+-overlay}"
  if [ "$DRY" = 1 ]; then say "serve: DRY vite from $SERVE_ROOT on $PORT"; return 0; fi
  say "serve: start on $PORT from $SERVE_ROOT (detached, not guarded: it runs until stopped)"
  mkdir -p "$data" "$cache" || return 1
  (
    cd "$SERVE_ROOT/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript" || exit 1
    SEMIO_PLUGIN=stdio-xlsx SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype SEMIO_BRAND= VITE_SEMIO_PLUGIN=stdio-xlsx VITE_SEMIO_RENDERER=react VITE_SEMIO_APP_ID= \
    S_OS_PORT=$PORT S_LOCAL_ONLY=1 S_HUB_URL= SEMIO_VITE_HMR=0 S_DATA_DIR="$data" SEMIO_VITE_CACHE_DIRECTORY="$cache" \
      nohup "$BUN" "$SERVE_ROOT/node_modules/vite/bin/vite.js" --mode prototype --config "$SERVE_ROOT/$config" --configLoader native --host 127.0.0.1 --port "$PORT" --strictPort > "$G/vite-$PORT.log" 2>&1 &
    print -r -- $! > "$G/vite.pid"
    [ "${FOREGROUND:-0}" != 1 ] || wait $!
  ) || return 1
  pid=$(cat "$G/vite.pid")
  while [ $i -lt 450 ]; do
    if lsof -nP -a -p "$pid" -iTCP:"$PORT" -sTCP:LISTEN >/dev/null 2>&1; then say "serve: listening on $PORT (pid $pid)"; return 0; fi
    if ! kill -0 "$pid" 2>/dev/null; then say "serve: process exited, see $G/vite-$PORT.log"; return 1; fi
    sleep 2; i=$((i + 1))
  done
  say "serve: not listening after 900 s, see $G/vite-$PORT.log"
  return 1
}

main() {
  say "boot: start (DRY=$DRY JOBS=$JOBS PORT=$PORT)"
  preflight || { say "boot: preflight failed, nothing built"; exit 1; }
  [ -z "$STAGE" ] || stage_root || { say "boot: stage refused, nothing built"; exit 2; }
  [ -n "$STAGE" ] || [ -z "$OVERLAY" ] || frozen_root || { say "boot: frozen copy refused, nothing built"; exit 2; }
  export SEMIO_PLUGIN_CATALOG=$CAT

  if [ "${SERVE_ONLY:-0}" = 1 ]; then
    export SEMIO_PLUGIN_CATALOG="$R/.cache/b/p/m/browser/prototype/sessions/stdio-xlsx"
    serve || exit 60
    say "boot: done, pane at http://127.0.0.1:$PORT/"; return 0
  fi

  if [ "${REGEN_CATALOG:-0}" = 1 ]; then
    ( cd "$R" && heavy catalog "$BUN" "$PRIOR/claude-pane-generate.ts" ) || { say "boot: catalog failed"; exit 10; }
  fi

  if [ "${ENGINES:-0}" = 1 ]; then
    ( cd "$R" && heavy engines zsh "$PRIOR/claude-pane-engines.sh" ) || { say "boot: engines failed (wasm-pack missing?)"; exit 11; }
    ( cd "$R" && step engines-publish "$BUN" "$PRIOR/claude-pane-engines-publish.ts" ) || { say "boot: engines publish failed"; exit 12; }
  fi

  if [ "${SKIP_STDIO:-0}" != 1 ]; then
    cargo_component semio-hub-stdio-component || { say "boot: stdio component build failed"; exit 20; }
  fi
  if [ "${SKIP_OFFICE:-0}" != 1 ]; then
    cargo_component semio-hub-stdio-office-xlsx-prototype-component || { say "boot: office XLSX prototype build failed"; exit 21; }
  fi

  if [ "$DRY" != 1 ]; then
    STDIO_WASM=${STDIO_WASM:-$(find_wasm semio_hub_stdio_component.wasm)}; OFFICE_WASM=${OFFICE_WASM:-$(find_wasm semio_hub_stdio_office_xlsx_prototype_component.wasm)}
    [ -f "$STDIO_WASM" ] && [ -f "$OFFICE_WASM" ] || { say "boot: component wasm missing (stdio=$STDIO_WASM office=$OFFICE_WASM)"; exit 22; }
    say "boot: stdio wasm $STDIO_WASM"; say "boot: office wasm $OFFICE_WASM"
  fi

  ( cd "$SCRIPTS_ROOT" && step support "$BUN" "${SUPPORT_SCRIPT:-$PRIOR/claude-pane-support.ts}" ) || { say "boot: support failed"; exit 40; }
  ( cd "$SCRIPTS_ROOT" && step component-catalog "$BUN" "${SESSION_SCRIPT:-$T/pane-session.ts}" "$G/native-plugin-build-catalog.json" ) || { say "boot: component catalog failed"; exit 41; }
  ( cd "$SCRIPTS_ROOT" && heavy publish env SEMIO_NATIVE_COMPONENT_CATALOG="$G/native-plugin-build-catalog.json" "$BUN" "${PUBLISH_SCRIPT:-$PRIOR/claude-pane-publish.ts}" $([ "${OFFICE_ONLY:-0}" = 1 ] || print -r -- stdio "$STDIO_WASM") stdio-office "$OFFICE_WASM" ) || { say "boot: publish failed"; exit 30; }
  ( cd "$SCRIPTS_ROOT" && step session "$BUN" "${SESSION_SCRIPT:-$T/pane-session.ts}" ) || { say "boot: session failed"; exit 41; }
  export SEMIO_PLUGIN_CATALOG="$R/.cache/b/p/m/browser/prototype/sessions/stdio-xlsx"
  ( cd "$SCRIPTS_ROOT" && step activate "$BUN" "${ACTIVATE_SCRIPT:-$T/pane-activate.ts}" ) || { say "boot: activate failed"; exit 50; }
  [ "${NO_SERVE:-0}" != 1 ] || { say "boot: published and activated; start the server with pane-serve.sh"; return 0; }
  serve || exit 60

  if [ "${JOURNEY:-0}" = 1 ]; then
    ( cd "$R" && XLSX_ORACLE_PYTHON=${XLSX_ORACLE_PYTHON:-$R/.venv/bin/python} step journey "$BUN" "$T/xlsx-window-model-journey.ts" en de --url=http://127.0.0.1:$PORT/ ) || { say "boot: journey failed, see $G/journey.log"; exit 70; }
  fi
  say "boot: done, pane at http://127.0.0.1:$PORT/"
}

main "$@"
