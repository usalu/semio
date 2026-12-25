#!/bin/sh
# 🧪️ First tools batch: under the build lock, brings the declared-action law into ~/.rb/rm and builds the lib tests; runs them outside the lock. A build that fails inside the added law restores ~/.rb/rm. Usage (repo root): sh <this file> "<packages>" [libtest filters]
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
if [ -z "$SEMIO_TICKET_BUILD_LOCKED" ]; then
  SEMIO_TICKET_RUN_STAGE=$(mktemp -d "$PWD/$ticket/🗑️generated/run.XXXXXX") || exit 3
  export SEMIO_TICKET_RUN_STAGE
  SEMIO_TICKET_BUILD_LOCKED=1 /usr/bin/lockf -k "$ticket/🗑️generated/remodel-turn.lock" /usr/bin/lockf -k "$ticket/🗑️generated/build.lock" sh "$0" "$@"
  status=$?
  [ "$status" = 0 ] || { echo "tools-first-batch: build failed, stage $SEMIO_TICKET_RUN_STAGE" >&2; exit "$status"; }
  shift 1
  python3 -I "$ticket/🐍️run-test-binaries.py" run "$SEMIO_TICKET_RUN_STAGE" "$@"
  libraries=$?
  python3 -I "$ticket/🐍️run-test-binaries.py" run "$SEMIO_TICKET_RUN_STAGE/editor" "$@" || exit $?
  exit "$libraries"
fi
python3 -I "$ticket/🐍️declared-law-rm.py" apply "$SEMIO_TICKET_RUN_STAGE" || exit 3
sh "$ticket/🐍️cargo-multi-test.sh" "$@"
status=$?
if [ "$status" = 0 ]; then
  SEMIO_TICKET_RUN_STAGE="$SEMIO_TICKET_RUN_STAGE/editor" sh -c 'mkdir -p "$SEMIO_TICKET_RUN_STAGE" && exec sh "$0"' "$ticket/🐍️cargo-editor-test.sh"
  status=$?
fi
if [ "$status" != 0 ] && grep -q 'paired-apps-history-and-convergence-laws' "$SEMIO_TICKET_RUN_STAGE/build.json" 2>/dev/null; then
  python3 -I "$ticket/🐍️declared-law-rm.py" restore "$SEMIO_TICKET_RUN_STAGE"
fi
exit "$status"
