#!/bin/bash
# 📮️ Puts all requests of a plant into the render queue at once and waits for them: `submit.sh <asset> <name>:<preview or check args, space separated>…`; a name starting with `check` is a check. Logs go to 🗑️generated/m10/<asset>-<name>.log.
d="$(cd "$(dirname "$0")" && pwd)"; a="$1"; shift
for spec in "$@"; do
  name="${spec%%:*}"; args="${spec#*:}"
  case "$name" in
    check*) ( "$d/run.sh" check "$a" $args > "$d/../../🗑️generated/m10/$a-$name.log" 2>&1 ) & ;;
    *) ( "$d/run.sh" sheet "$a" "$name" $args > "$d/../../🗑️generated/m10/$a-$name.log" 2>&1 ) & ;;
  esac
  sleep 0.05
done
wait
