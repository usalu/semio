#!/bin/sh
# 🔃 note (running) -> note probe -> gis -> gis probe -> stdio-text -> stdio -> fast flow -> full flow
G=🗑️generated
until [ -f $G/note2-last.txt ]; do sleep 30; done
echo "note-build $(tail -1 $G/$(cat $G/note2-last.txt).txt)"
SEMIO_LOAD_TRACE=1 PROBE_STDERR=$G/c12-note-export-err.txt python3 🐍️probe-flow.py 🧪️flow-note-export-stall.jsonl 900 > $G/c12-note-export.txt 2>&1; echo "note-export-probe exit $?"
rm -f $G/gis2-last.txt; sh 🐚️build-retry.sh semio-hub-gis-component:component:prototype gis2; echo "gis-build exit $?"
SEMIO_LOAD_TRACE=1 PROBE_STDERR=$G/c12-gis-create-err.txt python3 🐍️probe-flow.py 🧪️flow-gis-create-stall.jsonl 900 > $G/c12-gis-create.txt 2>&1; echo "gis-create-probe exit $?"
sh 🐚️build-retry.sh semio-hub-stdio-text-component:component:prototype stxt; echo "stdio-text-build exit $?"
sh 🐚️build-retry.sh semio-hub-stdio-component:component:prototype stdio; echo "stdio-build exit $?"
python3 🐍️probe-flow.py 🧪️flow-e2e-fast.jsonl 2400 > $G/c12-fast.txt 2>&1; echo "fast-flow exit $? $(tail -1 $G/c12-fast.txt)"
python3 🐍️probe-flow.py 🧪️flow-e2e.jsonl 3600 > $G/c12-full.txt 2>&1; echo "full-flow exit $? $(tail -1 $G/c12-full.txt)"
