#!/usr/bin/env bash
set -u
T="$(cd "$(dirname "$0")" && pwd)"
R="$(cd "$T/../../../../../../.." && pwd)"
O="$T/🗑️generated/claude-render-out"
B="$T/🗑️generated/browser-post-lifecycle-bundle"
CHROME="$HOME/.cache/ms-playwright/chromium-1248/chrome-linux64/chrome"
export CHROME_ARGS='["--no-sandbox","--headless=new","--enable-unsafe-webgpu","--enable-features=Vulkan,WebGPUDeveloperFeatures","--ignore-gpu-blocklist","--use-angle=vulkan"]'
mkdir -p "$O"; : > "$O/summary.txt"
cd "$R"
for row in 'puzzle-2d|editor|{}' 'puzzle-2d|viewer|{"interactive":false}' 'puzzle-3d|editor|{}' 'puzzle-5d|editor|{}'; do
  IFS='|' read -r m role args <<< "$row"
  for locale in en-US de-DE; do
    tag="$m-$role-$locale"
    S="[{\"m\":\"$m\",\"story\":\"ConcreteForest\",\"role\":\"$role\",\"args\":$args}]"
    d="$O/$tag"; mkdir -p "$d"
    repo capacity run --memory=2500 -- repo tools exec --light node -- "$T/claude-render-harness.mjs" "$B" "$d" "$CHROME" "$S" "$locale" > "$d/run.log" 2>&1
    if python3 -c "import json,sys;r=json.load(open('$d/claude-render-report.json'));sys.exit(0 if r and all(x['steps'][-1]['step']=='close' for x in r) else 1)" 2>/dev/null; then echo "PASS $tag" >> "$O/summary.txt"; else echo "FAIL $tag" >> "$O/summary.txt"; fi
  done
done
echo DONE >> "$O/summary.txt"
