#!/bin/sh
# 🧭 runs the gateway flows that need no plugin model (gaps, surface, validate, artifact-id, hub refusal, no-artifact, framework) and logs each to 🗑️generated/c27-<flow>.txt
G=🗑️generated
for f in ${1:-gaps surface validate validate-old artifact-id hub-folder-refusal no-artifact framework framework-capability}; do
  python3 🐍️probe-flow.py 🧪️flow-$f.jsonl 900 > $G/c27-$f.txt 2>&1; echo "$(date +%H:%M) flow-$f exit $? $(tail -1 $G/c27-$f.txt | cut -c1-300)"
done
