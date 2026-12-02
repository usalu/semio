#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
if [ "${1:-}" != --granted ]; then
  CAD_OVER_PCT=${CAD_VIEWER_OVER_PCT:-150} CAD_CAP_MB=${CAD_VIEWER_MAX_TREE_MB:-7680} exec sh "$here/admit.sh" "${CAD_VIEWER_MEMORY_MB:-5120}" 1 sh "$here/native-viewer-bounded.sh" --granted
fi

hub="$root/🌎️hub/🧩️compositions/📐️cad/📦️packages/🦀️rust"
exec sh "$here/link-probe.sh" cad-viewer-bounded-native-link "$hub" test -p semio-hub-cad --lib cad_viewer -- --test-threads=1 --nocapture
