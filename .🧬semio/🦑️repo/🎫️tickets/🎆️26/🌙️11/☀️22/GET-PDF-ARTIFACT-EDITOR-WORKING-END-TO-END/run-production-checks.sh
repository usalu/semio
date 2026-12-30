#!/bin/sh
# 🏁️ Runs one browser script of this ticket against a served pane: run-production-checks.sh <port> <output name> <script.ts> [steps…]
export LC_ALL=en_US.UTF-8 SEMIO_REPO_SELF_REINSTALL=off
T="$(cd "$(dirname "$0")" && pwd)"; port="$1"; name="$2"; script="$3"; shift 3
cd "$T/../../../../../../.." || exit 1
if [ -z "${PDF_ACCEPTANCE_PYTHON:-}" ] && [ -x "$T/🗑️generated/oracle-venv/bin/python" ]; then
  export PDF_ACCEPTANCE_PYTHON="$T/🗑️generated/oracle-venv/bin/python"
fi
export PDF_PANE_URL="http://127.0.0.1:$port/" PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-$HOME/Library/Caches/ms-playwright}" PDF_JOURNEY_OUT="$name" PDF_JOURNEY_FIXTURES="$T/🗑️generated/fixtures"
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}"
mkdir -p "$T/🗑️generated/$name"
exec repo tools exec --light bun -- "$T/$script" "$@"
