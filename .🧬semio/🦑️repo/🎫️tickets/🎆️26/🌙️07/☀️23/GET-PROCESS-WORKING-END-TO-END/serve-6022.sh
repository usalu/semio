#!/bin/zsh
# 🌐️ Supervised Process 3D react prototype dev server on 6022 (env from native-dev-serve-recipe.md): restarts vite whenever it exits; stop with `touch 🗑️generated/serve-6022.STOP`.
T=${0:A:h}
R=${T:h:h:h:h:h:h:h}
G="$T/🗑️generated"
B=${BUN_BINARY:-$(SEMIO_LANGUAGE=en repo tools exec --light bun -- -p process.execPath)} || exit $?
export SEMIO_VITE_CACHE_DIRECTORY=$R/.cache/b/p/m/vite/state/process3d-react-prototype SEMIO_LANGUAGE=en SEMIO_PLUGIN=process3d SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype VITE_SEMIO_PLUGIN=process3d VITE_SEMIO_RENDERER=react S_OS_PORT=6022
source "$T/wait-for-terminal.zsh"
stop_file="$G/serve-6022.STOP"
terminal_file="$G/serve-6022-guarded.status"
runner=
trap 'if [ -n "$runner" ]; then kill -TERM "$runner" 2>/dev/null; fi; exit 143' TERM INT
if lsof -nP -iTCP:6022 -sTCP:LISTEN >/dev/null 2>&1; then
  printf 'Process preview port 6022 is occupied\n' >&2
  exit 3
fi
if [ -f "$stop_file" ]; then rm -- "$stop_file" || exit $?; fi
cd "$R" || exit $?
while [ ! -f "$stop_file" ]; do
  rm -f -- "$terminal_file"
  SEMIO_LEASE_PRIORITY=interactive SEMIO_ADMISSION_STATUS_FILE="$terminal_file" SEMIO_SCHEDULER_DIRECTORY=${SEMIO_SCHEDULER_DIRECTORY:-$G/preview-scheduler} python3 "$T/guard-admitted-command.py" repo capacity run --operation=interactive-service --memory=1536 --cpu=1 -- "$B" node_modules/vite/bin/vite.js --force --mode prototype --config "$R/✏️s/🧑‍💻dev/🎭️variants/🏭️process/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --host 127.0.0.1 --port 6022 --strictPort >> "$G/serve-6022.txt" 2>&1 &
  runner=$!
  (
    while kill -0 "$runner" 2>/dev/null; do
      if [ -f "$stop_file" ]; then kill -TERM "$runner" 2>/dev/null; exit; fi
      sleep 2
    done
  ) &
  monitor=$!
  wait_for_terminal "$runner" "$terminal_file"
  printf 'vite exited %s %s\n' "$?" "$(date +%T)" >> "$G/serve-6022-exits.txt"
  runner=
  kill -TERM "$monitor" 2>/dev/null
  wait "$monitor" 2>/dev/null
  [ -f "$stop_file" ] || sleep 3
done
