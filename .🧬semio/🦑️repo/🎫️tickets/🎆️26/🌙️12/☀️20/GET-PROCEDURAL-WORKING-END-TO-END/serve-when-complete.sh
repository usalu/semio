#!/bin/bash
# 🚦️ Serves one procedural playground: waits until every source module is replicated, builds, and waits again only when a build still met a missing module.
set -u
cd "$(dirname "$0")/../../../../../../.." || exit 1
ticket="$(dirname "$0")"; case "$ticket" in /*) ;; *) ticket="$PWD/$ticket";; esac
variant="$1"; log="$2"
for attempt in 1 2 3 4 5 6; do
  until python3 -I "$ticket/source-completeness.py" "$PWD" 10 > "$log.missing"; do sleep 20; done
  echo "sources complete $(date +%T), attempt $attempt" >> "$log"
  SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype repo ./📜️script.ts dev playground "$variant" react prototype > "$log.run" 2>&1 &
  build=$!; tail -n +1 -f "$log.run" >> "$log" & follow=$!
  wait $build; status=$?; sleep 2; kill $follow
  echo "exit $status attempt $attempt" >> "$log"
  grep -qE "unresolved-module|Cannot find module" "$log.run" || exit $status
done
exit 1
