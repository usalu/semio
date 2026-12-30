#!/bin/sh
# Every journey against the served site, the next guest's priorities first.
# Each journey waits for its turn at 🚦️browser-turn.sh.
# Usage: sh 🐍️full-run.sh [url]   logs: 🗑️generated/verify/full/<batch>.log
cd "$(dirname "$0")" || exit 1
export SEMIO_PROBE_URL="${1:-http://127.0.0.1:6081/}"
out=🗑️generated/verify/full
mkdir -p "$out"
batch() {
  name="$1"
  shift
  echo "== $name: site $(stat -f '%Sm' -t '%d %H:%M:%S' 🗑️generated/site/index.html 2>/dev/null)" | tee "$out/$name.log"
  for journey in "$@"; do
    # One browser at a time across all lanes: every journey takes its own turn.
    sh 🚦️browser-turn.sh "${NOTE_PRIORITY:-3}" note-verify node 🐍️journeys.mjs "$journey" >>"$out/$name.log" 2>&1
  done
  grep "^==\|^FAIL" "$out/$name.log" | cut -c1-300
}
batch 1-held-key held-arrow-key
batch 2-replace replace-keeps-everything
batch 3-photos photo-import import-large-files
batch 4-commands refused-then-edit group-reorder delete-all-big
batch 5-export-large export-large-note
batch 6-large large-text
batch 7-documents new-and-emptied import-and-reload confirm-dialogs
batch 8-export export-all-formats export-with-image export-json-reimport
batch 9-persistence first-visit persistence-reload close-right-after-edit reopen-quickly typing-before-arrival two-tabs corrupt-archive undo-after-reload undo-two-tabs text-field-commit
batch 10-editing move insert-every-kind widget-checklist widget-kanban widget-poll widget-timer widget-code widget-chart widget-bookmark widget-sticky-shape-frame widget-connector
batch 11-editing inspector arrange text-styling tables images math pencil undo-redo clipboard find import-every-type
batch 12-surroundings german no-default-language dark-mode mobile-touch keyboard-only unsupported-browser offline-after-load
# Skipped until notes over 1 MiB of history open: reopen-24-pictures large-assets large-single-items large-5000
