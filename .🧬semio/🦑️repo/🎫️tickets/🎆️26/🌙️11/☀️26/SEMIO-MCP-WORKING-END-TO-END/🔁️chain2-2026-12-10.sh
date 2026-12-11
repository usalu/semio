#!/bin/sh
# 🔂 gis (running) -> gis probe -> note -> note probe -> stdio-text -> stdio -> fast flow -> full flow
G=🗑️generated
until [ -f $G/gis-s-last.txt ]; do sleep 30; done
echo "gis-build $(tail -1 $G/$(cat $G/gis-s-last.txt).txt)"
SEMIO_LOAD_TRACE=1 PROBE_STDERR=$G/c11-gis-create-err.txt python3 🐍️probe-flow.py 🧪️flow-gis-create-stall.jsonl 900 > $G/c11-gis-create.txt 2>&1; echo "gis-create-probe exit $?"
rm -f $G/note2-last.txt; sh 🐚️build-retry.sh semio-hub-note-component:component:prototype note2; echo "note-build exit $?"
SEMIO_LOAD_TRACE=1 PROBE_STDERR=$G/c11-note-export-err.txt python3 🐍️probe-flow.py 🧪️flow-note-export-stall.jsonl 900 > $G/c11-note-export.txt 2>&1; echo "note-export-probe exit $?"
sh 🐚️build-retry.sh semio-hub-stdio-text-component:component:prototype stxt; echo "stdio-text-build exit $?"
sh 🐚️build-retry.sh semio-hub-stdio-component:component:prototype stdio; echo "stdio-build exit $?"
python3 🐍️probe-flow.py 🧪️flow-e2e-fast.jsonl 2400 > $G/c11-fast.txt 2>&1; echo "fast-flow exit $? $(tail -1 $G/c11-fast.txt)"
python3 🐍️probe-flow.py 🧪️flow-e2e.jsonl 3600 > $G/c11-full.txt 2>&1; echo "full-flow exit $? $(tail -1 $G/c11-full.txt)"
