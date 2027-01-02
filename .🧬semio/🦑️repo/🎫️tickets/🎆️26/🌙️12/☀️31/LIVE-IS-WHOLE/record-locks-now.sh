#!/bin/bash
# 🔒️ Asks the Macs for their own texts of one of my lock stages and writes the record in the same breath, since a lock changes with every build there. Usage, from the checkout root: bash record-locks-now.sh <stage without -stage> <reasons.tsv>
D=$(dirname "$0"); F=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; T=$(mktemp)
python3 -I "$F/own-texts.py" "$1-stage" > "$T" 2>&1; grep -vE "g1-m(02|03|05|06|08|11|12|17|22) " "$T" > "$T.run"
python3 -I "$D/record-read-and-joined.py" "$1-stage" "$T.run" "$2"; python3 -I "$F/read-and-joined.py" "$1-stage" | cut -c1-60; python3 -I "$F/stage-sum.py" "$1-stage"; date +%T
