#!/bin/zsh
# usage (cwd = checkout): build-proof.sh   rebuilds both stage manifests and the mirror overlay, patches the one depth-dependent .gitignore path of the ticket-generated test inside the OVERLAY only, writes the file list
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
G="$T/wave-1127/🗑️generated/H273"; mkdir -p "$G"
python3 "$T/🧰️scripts/H273/mk-stage.py" $SP/H273/stage-ownership stage-ownership "Ticket output ownership table: tracked files and live writers stop the sweep and the collection, one guard for every actor" || exit 1
python3 "$T/🧰️scripts/H273/mk-stage.py" $SP/H273/stage-claims stage-claims "Declared file claims (events, first claimer wins, ttl) and a per-agent output folder below the ticket generated folder" || exit 1
python3 "$T/🧰️scripts/H273/make-mirror-proof.py" "$T/🧰️scripts/H273/proof" $SP/H273/stage-ownership $SP/H273/stage-claims > "$G/files.txt" || exit 1
python3 - "$T/🧰️scripts/H273/proof/tg/🧪️tests/🟦️.ts" <<'P'
import sys
p=sys.argv[1];s=open(p,encoding="utf8").read()
old='join(import.meta.dir,"../../../../../../../../../../../.gitignore")'
assert old in s
open(p,"w",encoding="utf8").write(s.replace(old,'"/Users/ueli/Documents/semio/.gitignore"'))
P
