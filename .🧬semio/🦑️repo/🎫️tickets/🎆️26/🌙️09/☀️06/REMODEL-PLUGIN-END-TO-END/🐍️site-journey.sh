#!/bin/sh
# 🧭️ Runs the live journey against the finished site folder, served as plain files. Usage (repo root): sh <this file> [folder]
export LC_ALL=en_US.UTF-8
ticket="$(cd "$(dirname "$0")" && pwd)"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
out="$ticket/🗑️generated/live-journey/site"
rm -rf "$out"; mkdir -p "$out"
"$bun" "$ticket/📜️pages-server.mjs" "${1:-$HOME/Documents/remodel.semio-tech.com}" 60355 > "$out/server.log" 2>&1 &
server=$!
trap 'kill $server' EXIT
sleep 1
status=0
go() {
    name="$1"; steps="$2"; shift 2
    "$bun" "$ticket/🧪️remodel-live-journey/📜️journey.mjs" --url http://127.0.0.1:60355/ --keep-server --packed --steps "$steps" --out "$out/$name" "$@" > "$out/$name.log" 2>&1 || status=1
    echo "== $name $(date +%T)"
    grep -E '^(PASSED|FAILED|SKIPPED)' "$out/$name.log" | cut -c1-400
}
go boot boot,shell-not-found
go large import-large
go import import
go toggle import-toggle
go run run,results,model-window,undo-redo,export-mesh,document --panels tasks,tool-runs
go video video
go rest sizes,unusable,viewer,german
go tools-run tools-run --shared "$out"
go tools-export tool-export-formats,tool-export-options,tool-export-cancel --shared "$out"
go tools-edit tool-edit-simplify,tool-edit-smooth,tool-edit-fill-holes,tool-edit-remove-small --shared "$out"
go tools-faces tool-edit-keep-largest,tool-edit-flip-normals,tool-face-delete,tool-face-verbs --shared "$out"
go tools-view tool-display-modes,tool-camera-view,tool-camera-pick,tool-inspection,tool-match-zoom --shared "$out"
go tools-align tool-align-scale,tool-ground-points,tool-origin-point,tool-ground-auto --shared "$out"
go tools-region tool-region-crop,tool-region-handles --shared "$out"
go tools-viewer tool-viewer-display,tool-viewer-previews --shared "$out"
go tools-words tool-presets,tool-guidance,tool-german-panels,tool-accessibility --shared "$out"
go tools-shell tool-empty-state,tool-reload-notice --shared "$out"
go tools-retake tool-retake-advice --shared "$out"
go shell shell-sample,shell-autosave,shell-documents,shell-storage-full,shell-storage-refused,shell-two-tabs,shell-download-500,shell-download-cut,shell-width-768,shell-width-375
go proof shell-reopen-finished,shell-reopen-finished-german,shell-dismiss-finished,shell-dismiss-aborted,shell-empty-window,shell-reopen-photos,shell-reopen-glb,shell-reopen-hidden
sort "$out/server.log" | uniq -c | sort -rn | head -10
exit "$status"
