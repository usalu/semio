#!/bin/sh
# 🧭 Checks the staged Pages release in Chromium and WebKit before updating the publishing checkout.
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"
output="${SEMIO_REMODEL_VERIFY_DIR:-$ticket/🗑️generated/release-1226/verified}"
candidate="${SEMIO_REMODEL_CANDIDATE_DIR:-$ticket/🗑️generated/candidate-1226}"
port="${SEMIO_REMODEL_VERIFY_PORT:-0}"
journey="$ticket/🧪️remodel-live-journey/📜️journey.mjs"
export SEMIO_LANGUAGE=en
if [ "${SEMIO_TICKET_VERIFY_LOCKED:-}" != 1 ]; then
    SEMIO_TICKET_VERIFY_LOCKED=1 exec /usr/bin/lockf -k "$ticket/🗑️generated/remodel-turn.lock" sh "$0" "$@"
fi
repo tools exec --light python -- -I -c '
from pathlib import Path
import sys
root, candidate, report = (Path(arg).resolve() for arg in sys.argv[1:])
if (candidate == root or report == root or not candidate.is_relative_to(root) or not report.is_relative_to(root)
        or candidate.is_relative_to(report) or report.is_relative_to(candidate)):
    raise SystemExit("use separate candidate and verification directories inside the ticket generated folder")
' "$ticket/🗑️generated" "$candidate" "$output"
mkdir -p "$output"
rm -f "$output/release-passed.json"
: "${SEMIO_REMODEL_EXPECTED_CORE_SHA256:?supply the verified optimized Remodel core digest}"
export SEMIO_REMODEL_EXPECTED_CORE_SHA256
test -s "$candidate/index.html"
repo tools exec --light bun -- "$ticket/📜️audit-remodel-pages.ts" "$candidate" "$output/asset-audit.json"
repo tools exec --light bun -- "$ticket/📜️pages-server.mjs" "$candidate" "$port" > "$output/server.log" 2>&1 &
server=$!
cleanup() {
    kill "$server" 2>/dev/null || true
    wait "$server" 2>/dev/null || true
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
for attempt in 1 2 3 4 5; do
    origin="$(sed -n 's/^PAGES_ORIGIN \(http:\/\/127\.0\.0\.1:[1-9][0-9]*\/\)$/\1/p' "$output/server.log")"
    [ -n "$origin" ] && break
    kill -0 "$server" 2>/dev/null || break
    sleep 1
done
if [ -z "$origin" ]; then
    cat "$output/server.log" >&2
    exit 1
fi
curl --fail --silent --max-time 5 --output /dev/null "$origin"

verify() {
    group="$1"; steps="$2"; shift 2
    repo tools exec --light bun -- "$journey" --url "$origin" --keep-server --packed --published "${SEMIO_REMODEL_NATIVE_MODULES:-/Volumes/SemioBuild/state/b/p/m/browser/release/modules}" --steps "$steps" --out "$output/$group" "$@"
}
status=0
verify canonical shell-canonical-examples,shell-canonical-examples-catalog,shell-examples-keyboard-only,shell-examples-touch,shell-menu-keyboard-focus,shell-menu-tab-dismissal,tool-accessibility || status=1
verify webkit shell-canonical-examples,shell-menu-keyboard-focus,shell-menu-tab-dismissal,shell-width-375,shell-width-768,shell-two-tabs,shell-two-tabs-pending-edit,shell-model-controls,shell-model-keyboard --browser webkit || status=1
if [ -n "${SEMIO_REMODEL_FIREFOX_EXECUTABLE:-}" ]; then
    SEMIO_FIREFOX_CANONICAL_EXAMPLES=1 repo tools exec --light bun -- "$ticket/🧪️firefox-smoke.mjs" "$SEMIO_REMODEL_FIREFOX_EXECUTABLE" "$origin" "$output/firefox" || status=1
fi
verify reopen shell-reopen-finished,shell-reopen-finished-german,shell-reopen-glb,shell-reopen-photos || status=1
verify webkit-reopen shell-reopen-finished,shell-reopen-glb,shell-reopen-photos --browser webkit || status=1
verify shell boot,german,shell-not-found,shell-empty-window,shell-width-375,shell-width-768 || status=1
verify samples shell-sample,shell-model-controls,shell-export-finished,tool-export-finished-obj-1024,shell-model-keyboard || status=1
verify documents shell-autosave,shell-documents || status=1
verify media import-photo-mime,import-large,unusable,viewer || status=1
verify recovery shell-storage-full,shell-storage-refused,shell-two-tabs,shell-two-tabs-pending-edit,shell-download-manifest,shell-download-500,shell-download-cut,shell-dismiss-aborted || status=1
verify video video --max-repeats 1 || status=1
verify reconstruct import,run,results,point-quality,model-window,export-mesh-fresh,undo-redo,save-reconstruction,export-mesh,document,shell-reopen-reconstruction --source import || status=1
if [ "$status" -eq 0 ]; then
    repo tools exec --light bun -- "$ticket/📜️audit-remodel-pages.ts" "$candidate" "$output/asset-audit-recheck.json"
    cmp "$output/asset-audit.json" "$output/asset-audit-recheck.json"
    repo tools exec --light python -- -I - "$output" "$SEMIO_REMODEL_EXPECTED_CORE_SHA256" <<'PYMARKER'
from pathlib import Path
import hashlib
import json
import sys
directory = Path(sys.argv[1])
audit = (directory / "asset-audit.json").read_bytes()
evidence = json.loads(audit)
if evidence["findings"] or evidence["coreSha256"] != sys.argv[2]:
    raise SystemExit("Pages verification did not use the expected optimized core")
(directory / "release-passed.json").write_text(json.dumps({"coreSha256": sys.argv[2], "auditSha256": hashlib.sha256(audit).hexdigest()}) + "\n", encoding="utf-8")
PYMARKER
fi
exit "$status"
