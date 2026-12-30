#!/bin/sh
# A cargo that ignores SIGTERM, as a compiler that does not stop on request.
[ -n "$FAKE_PID" ] || exit 0
trap '' TERM
echo "$$" >"$FAKE_PID"
while :; do sleep 1; done
