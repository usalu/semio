#!/bin/sh
# 🔁 note build -> note export probe -> gis build -> gis create probe -> fast flow -> full flow; one heavy step at a time
G=🗑️generated
until [ -f $G/note-s-last.txt ]; do sleep 30; done
echo "note-build $(tail -1 $G/$(cat $G/note-s-last.txt).txt)"
SEMIO_LOAD_TRACE=1 PROBE_STDERR=$G/c10-note-export-err.txt python3 🐍️probe-flow.py 🧪️flow-note-export-stall.jsonl 900 > $G/c10-note-export.txt 2>&1; echo "note-export-probe exit $?"
sh 🐚️build-retry.sh semio-hub-gis-component:component:prototype gis-s; echo "gis-build exit $?"
PROBE_STDERR=$G/c10-gis-create-err.txt python3 🐍️probe-flow.py 🧪️flow-gis-create-stall.jsonl 900 > $G/c10-gis-create.txt 2>&1; echo "gis-create-probe exit $?"
python3 🐍️probe-flow.py 🧪️flow-e2e-fast.jsonl 2400 > $G/c10-fast.txt 2>&1; echo "fast-flow exit $? $(tail -1 $G/c10-fast.txt)"
python3 🐍️probe-flow.py 🧪️flow-e2e.jsonl 3600 > $G/c10-full.txt 2>&1; echo "full-flow exit $? $(tail -1 $G/c10-full.txt)"
