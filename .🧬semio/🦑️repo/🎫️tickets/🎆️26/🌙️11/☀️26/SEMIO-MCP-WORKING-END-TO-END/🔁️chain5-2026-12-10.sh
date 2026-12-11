#!/bin/sh
# 🔄 gateway (running) -> gateway flows -> gis -> gis probe -> note -> note probe -> stdio-text -> stdio -> fast flow -> full flow
G=🗑️generated
ok() { for f in $G/gwv*-[0-9]*.txt; do [ "$(tail -1 "$f")" = "EXIT 0" ] && { echo "$f"; return 0; }; done; return 1; }
until ok >/dev/null; do sleep 30; done
echo "gateway-build ok $(ok)"
for f in gaps surface validate validate-old artifact-id hub-folder-refusal no-artifact framework framework-capability; do
  [ -f 🧪️flow-$f.jsonl ] && { python3 🐍️probe-flow.py 🧪️flow-$f.jsonl 900 > $G/c14-$f.txt 2>&1; echo "flow-$f exit $? $(tail -1 $G/c14-$f.txt)"; }
done
rm -f $G/gis3-last.txt; sh 🐚️build-retry.sh semio-hub-gis-component:component:prototype gis3; echo "gis-build exit $?"
SEMIO_LOAD_TRACE=1 PROBE_STDERR=$G/c14-gis-create-err.txt python3 🐍️probe-flow.py 🧪️flow-gis-create-stall.jsonl 900 > $G/c14-gis-create.txt 2>&1; echo "gis-create-probe exit $? $(tail -1 $G/c14-gis-create.txt)"
rm -f $G/note3-last.txt; sh 🐚️build-retry.sh semio-hub-note-component:component:prototype note3; echo "note-build exit $?"
SEMIO_LOAD_TRACE=1 PROBE_STDERR=$G/c14-note-export-err.txt python3 🐍️probe-flow.py 🧪️flow-note-export-stall.jsonl 900 > $G/c14-note-export.txt 2>&1; echo "note-export-probe exit $? $(tail -1 $G/c14-note-export.txt)"
sh 🐚️build-retry.sh semio-hub-stdio-text-component:component:prototype stxt; echo "stdio-text-build exit $?"
sh 🐚️build-retry.sh semio-hub-stdio-component:component:prototype stdio; echo "stdio-build exit $?"
python3 🐍️probe-flow.py 🧪️flow-e2e-fast.jsonl 2400 > $G/c14-fast.txt 2>&1; echo "fast-flow exit $? $(tail -1 $G/c14-fast.txt)"
python3 🐍️probe-flow.py 🧪️flow-e2e.jsonl 3600 > $G/c14-full.txt 2>&1; echo "full-flow exit $? $(tail -1 $G/c14-full.txt)"
