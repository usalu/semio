#!/usr/bin/env bash
cd "$(dirname "$0")"
while tasklist 2>/dev/null | grep -q " 9156 "; do sleep 5; done
LABEL="$1" TRACE=1 bash de-test.sh "${@:2}"
