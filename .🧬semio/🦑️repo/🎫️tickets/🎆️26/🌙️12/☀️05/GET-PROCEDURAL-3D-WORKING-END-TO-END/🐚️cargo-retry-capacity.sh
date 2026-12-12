#!/usr/bin/env bash
# 🔁️ Reruns one `repo cargo` invocation while it exits 3 (a unit was refused for lack of host memory, nothing was judged); logs to $1.N.log, final code to $1.exit; the remaining arguments follow `repo cargo`.
log="$1"; shift
cd "${CARGO_DIR:-/Users/ueli/Documents/semio}" || exit 2
for i in $(seq 1 12); do
  mkdir -p "$(dirname "$log")"
  repo cargo "$@" > "$log.$i.log" 2>&1; code=$?
  echo "attempt $i exit $code" >> "$log.attempts"
  grep -q "NOT RUN (capacity" "$log.$i.log" && code=3
  [ "$code" -ne 3 ] && [ "$code" -ne 75 ] && [ "$code" -ne 76 ] && break
  sleep 20
done
echo "$code" > "$log.exit"
