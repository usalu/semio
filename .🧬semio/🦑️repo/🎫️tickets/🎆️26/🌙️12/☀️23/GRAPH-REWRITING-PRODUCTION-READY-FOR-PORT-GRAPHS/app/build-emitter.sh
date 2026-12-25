#!/bin/sh
# 🛂️ Publishes the descriptor emitter and records start and end. Run through ../one-cargo.sh.
cd "$(dirname "$0")/../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust" || exit 1
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}" SEMIO_BUILD_MODE=prototype
echo "start $(date '+%F %T')"
repo ./📜️script.ts build "--host-platform=$(uname -s | tr '[:upper:]' '[:lower:]')"
code=$?
echo "end $(date '+%F %T') exit $code"
exit "$code"
