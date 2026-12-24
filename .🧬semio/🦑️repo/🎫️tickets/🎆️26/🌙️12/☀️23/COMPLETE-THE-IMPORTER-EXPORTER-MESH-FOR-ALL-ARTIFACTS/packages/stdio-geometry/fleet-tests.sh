#!/usr/bin/env bash
# 🛰️ Sends operations to the fleet one after another. Usage: fleet-tests.sh "test-file <path>"|"check <workspace>"...
here="$(cd "$(dirname "$0")" && pwd)"
index=0
for operation in "$@"; do
  index=$((index + 1))
  verb="${operation%% *}"
  target="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/${operation#* }"
  [ "$verb" = check ] && verb="cargo check"
  log="$here/🗑️generated/fleet-geometry-$$-$index.log"
  for attempt in 1 2 3 4; do
    bash "$here/../../fleet-when-fresh.sh" --on any --memory=1000 --headroom=1000 --seconds=900 --language=en $verb "$target" >"$log" 2>&1
    code=$?
    [ "$code" = 143 ] || grep -q "no worker could take" "$log" || break
    sleep 120
  done
  echo "== $index ${operation#* } exit $code attempts $attempt"
  grep -E "^error|test result|panicked|First failure|no worker|could not|No such file" "$log" | head -8 | cut -c1-280
done
