#!/bin/zsh
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION" || exit 1
G=🗑️generated/RS77; R=/Users/ueli/semio-wave-sp/1206/RS77
for pair in "$@"; do o=${pair%%:*}; n=${pair##*:}
python3 🧰️scripts/RS77-q.py $G/m.txt $G/mq.txt ${=$(cat $G/maps3.txt)}
python3 - $G <<'PY'
import sys
G=sys.argv[1]
d={l.split()[0]:l.split()[1] for l in open(G+"/m.txt").read().splitlines()}
maps=dict(a.split("=") for a in open(G+"/maps3.txt").read().split())
with open(G+"/mq.txt","a") as f:
    for old in maps:f.write("OLD%s %s\n"%(old,d[old]))
PY
echo "## $o"; python3 🧰️scripts/RS77-rebase.py $G/mq.txt $o $R/$n $n 2>&1 | /usr/bin/grep -v "^ok"
if [ -s $R/$n.conflicts ]; then echo STOP; cat $R/$n.conflicts; exit 2; fi
python3 🧰️scripts/RS77-final.py $R/$n | tail -1; echo -n " $o=$n:$R/$n" >> $G/maps3.txt
done
