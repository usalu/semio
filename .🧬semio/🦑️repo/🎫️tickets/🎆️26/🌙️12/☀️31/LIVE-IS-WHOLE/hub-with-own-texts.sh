#!/bin/sh
# 🗝️ ONLY after the coordinating session's yes for exactly the sums named: enters them into the stage, reads the authors' files again and lands. Usage, from the checkout root: sh hub-with-own-texts.sh <stage> <reason> <sum,sum…> <text in the path>=<machine>…
D="$(dirname "$0")"; s="$1"; r="$2"; a="$3"; shift 3
python3 -I -c 'import json,os,sys;p=os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/stage.json";J=json.load(open(p));J["ownTextsReason"]=sys.argv[2];J["ownTextsAllowed"]=sys.argv[3].split(",");json.dump(J,open(p,"w"),ensure_ascii=False,indent=1)' "$s" "$r" "$a" || exit 1
k="$(python3 -I .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/stage-sum.py "$s" | cut -d' ' -f1)"; echo "sum with the entries $k"; exec python3 -I "$D/land-named-crates.py" "$s" "$k" "$@"
