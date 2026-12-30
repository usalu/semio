#!/bin/sh
# Builds the canvas fixture into the generated folder and serves it on 127.0.0.1:8765 (run from the repo root).
set -e
T="$(dirname "$0")"
D="$T/🗑️generated/canvas-fixture"
mkdir -p "$D"
repo tools exec --light bun -- build "$T/🧪️block2d-canvas-fixture.tsx" --outdir "$D" --target browser --define 'process.env.NODE_ENV="development"' --define 'import.meta.env={}' --external '*?url' --external 'node:*' --external 'bun:*' >/dev/null 2>&1 || true
cat > "$D/index.html" <<'HTML'
<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>block2d canvas fixture</title>
<link rel="stylesheet" href="./🧪️block2d-canvas-fixture.css">
<style>body{margin:0;font-family:sans-serif}.relative{position:relative}.absolute{position:absolute}.inset-0{inset:0}.inset-x-0{left:0;right:0}.flex{display:flex}.justify-center{justify-content:center}.h-full{height:100%}.w-full{width:100%}.pointer-events-none{pointer-events:none}.pointer-events-auto{pointer-events:auto}.touch-none{touch-action:none}.min-h-11{min-height:44px}.min-w-11{min-width:44px}canvas{display:block;width:100%;height:100%}[data-drawing-surface]{height:400px;width:100%}[data-drawing-surface]>div{width:100%;height:100%}</style>
<div id="root"></div>
<script type="importmap">{"imports":{"node:fs/promises":"data:text/javascript,export const readFile=()=>{}","node:path":"data:text/javascript,export const dirname=()=>'';export const join=()=>''","node:url":"data:text/javascript,export const fileURLToPath=()=>''"}}</script>
<script>var __promiseAll=Promise.all.bind(Promise);var process={env:{}};</script>
<script type="module" src="./🧪️block2d-canvas-fixture.js"></script>
HTML
cd "$D" && exec python3 -m http.server 8765 --bind 127.0.0.1
