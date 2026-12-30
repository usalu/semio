#!/bin/sh
# 🏗️ Rebuilds the verified native release workspace and stages a new Pages candidate.
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"
generated="$ticket/🗑️generated"
case "${1:-}" in
    "") ;;
    --bundle-only)
        if [ -z "${SEMIO_REMODEL_NATIVE_SOURCE_ROOT:-${SEMIO_REMODEL_TICKET_SOURCE_ROOT:-}}" ]; then
            echo "--bundle-only requires SEMIO_REMODEL_NATIVE_SOURCE_ROOT for the built component" >&2
            exit 2
        fi
        ;;
    *) echo "usage: $0 [--bundle-only]" >&2; exit 2 ;;
esac
mkdir -p "$generated"
if [ "${SEMIO_TICKET_BUILD_LOCKED:-}" != 1 ]; then
    SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$generated/remodel-turn.lock" /usr/bin/lockf -k "$generated/build.lock" sh "$0" "$@"
fi

copy="$HOME/.rb/pg"
export LC_ALL=en_US.UTF-8 SEMIO_LANGUAGE=en
if [ "${1:-}" != --bundle-only ]; then
    printf '%s\n' "Preparing Remodel release sources"
    repo tools exec --light python -- -I "$ticket/🐍️release-overlay-1226.py" "$PWD" "$copy"
    repo tools exec --light python -- -I "$ticket/🐍️release-native-folder-1226.py" "$PWD" "$copy"
    repo tools exec --light python -- -I "$ticket/🐍️release-optimizer-custody.py" "$copy"
    repo tools exec --light python -- -I "$ticket/🐍️release-emitter-pin.py" "$PWD" "$copy" --apply
    printf '%s\n' "Building the release component"
    SEMIO_PLAYGROUND_REFRESH=off SEMIO_PLAYGROUND_COPY="$copy" sh "$ticket/🐍️playground-component.sh"
fi

raw="${SEMIO_REMODEL_SITE_OUTPUT:-$generated/site}"
candidate="${SEMIO_REMODEL_CANDIDATE_DIR:-$generated/candidate-1226}"
repo tools exec --light python -- -I -c '
from pathlib import Path
import sys
parent, raw, candidate = [Path(argument).resolve() for argument in sys.argv[1:]]
if (not raw.is_relative_to(parent) or not candidate.is_relative_to(parent) or raw == parent or candidate == parent
        or raw.is_relative_to(candidate) or candidate.is_relative_to(raw)):
    raise SystemExit("use separate build and candidate directories inside the ticket generated folder")
' "$generated" "$raw" "$candidate"
if [ -n "${SEMIO_REMODEL_NATIVE_SOURCE_ROOT:-}" ]; then
    proof="$generated/release-native-provenance"
    SEMIO_FOLDER_VERIFY_ONLY=1 SEMIO_FOLDER_REPORT_DIR="$proof" \
        SEMIO_FOLDER_EXPECT_SOURCE_ROOT="$SEMIO_REMODEL_NATIVE_SOURCE_ROOT" \
        SEMIO_FOLDER_MATERIALIZED_MODULES="${SEMIO_REMODEL_NATIVE_MODULES:-/Volumes/SemioBuild/state/b/p/m/browser/release/modules}" \
        repo tools exec --light bun -- "$ticket/folder-guest-probe.ts"
    expected="$(repo tools exec --light python -- -I -c 'from pathlib import Path; import json, sys; print(json.loads(Path(sys.argv[1]).read_bytes())["coreSha256"])' "$proof/folder-release-provenance.json" | awk '/^[0-9a-f]+$/ && length($0) == 64 { print }')"
    test -n "$expected"
    if [ -n "${SEMIO_REMODEL_EXPECTED_CORE_SHA256:-}" ]; then
        test "$SEMIO_REMODEL_EXPECTED_CORE_SHA256" = "$expected"
    fi
    export SEMIO_REMODEL_EXPECTED_CORE_SHA256="$expected"
fi
renderer_input="${SEMIO_REMODEL_NATIVE_SOURCE_ROOT:-${SEMIO_REMODEL_TICKET_SOURCE_ROOT:-$PWD}}"
if [ "${SEMIO_REMODEL_OVERLAYS:-on}" = on ]; then
repo tools exec --light python -- -I "$ticket/🐍️release-web-overlay-1226.py" "$renderer_input" "$copy" --browser-commit-relay
repo tools exec --light python -- -I "$ticket/🐍️release-web-overlay-1226.py" "$renderer_input" "$copy" --layout-band-resize
repo tools exec --light python -- -I "$ticket/🐍️release-web-overlay-1226.py" "$renderer_input" "$copy" --folder-exchange
repo tools exec --light python -- -I "$ticket/🐍️release-panel-bounds.py" "$renderer_input" "$copy"
repo tools exec --light python -- -I "$ticket/🐍️release-menu-focus.py" "$copy"
repo tools exec --light python -- -I "$ticket/🐍️release-menu-leaves.py" "$renderer_input" "$copy"
repo tools exec --light python -- -I "$ticket/🐍️release-examples-focus.py" "$PWD" "$copy" --apply
repo tools exec --light python -- -I "$ticket/🐍️release-kept-readback-1226.py" "$PWD" "$copy" --apply
repo tools exec --light python -- -I "$ticket/🐍️release-kept-readback-binding-1226.py" "$renderer_input" "$copy" --apply
repo tools exec --light python -- -I "$ticket/🐍️typed-size-refusal-overlay.py" "$renderer_input" "$copy" --apply
repo tools exec --light bun -- "$ticket/pinned-terminal-overlay-candidate.ts" --target-root="$copy" --apply
fi
printf '%s\n' "Bundling the Pages site"
if ! SEMIO_PLAYGROUND_COPY="$copy" SEMIO_REMODEL_SITE_OUTPUT="$raw" sh "$ticket/🐍️site-build.sh" > "$generated/release-1226-bundle.log" 2>&1; then
    tail -40 "$generated/release-1226-bundle.log"
    exit 1
fi
worker="$raw/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js"
repo tools exec --light bun -- "$ticket/📜️shard-worker-regen.ts" "$worker" "$renderer_input"
repo tools exec --light bun -- build --no-bundle "$worker" > /dev/null
grep -q 'semio.boot-progress' "$worker"
repo tools exec --light bun -- "$ticket/📜️release-browser-pack.ts" "$raw"
if [ -n "${SEMIO_REMODEL_MANIFEST_SOURCE_SHA256:-}" ]; then
    worker_audit="$generated/frozen-worker-audit.json"
    repo tools exec --light bun -- "$ticket/📜️audit-remodel-pages.ts" "$raw" "$worker_audit"
    repo tools exec --light node -- "$ticket/🧪️release-shard-worker-activation.mjs" "$worker_audit" --native-manifest "$SEMIO_REMODEL_MANIFEST_SOURCE_SHA256"
fi
repo tools exec --light python -- -I "$ticket/🐍️site-publish.py" "$raw" "$candidate"
