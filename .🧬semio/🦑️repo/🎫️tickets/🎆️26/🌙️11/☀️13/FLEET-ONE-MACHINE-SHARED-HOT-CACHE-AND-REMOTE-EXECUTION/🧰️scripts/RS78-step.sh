#!/bin/zsh
# usage: RS78-step.sh <id>   rebases the stage onto the simulated chain (landing order by after), lists the conflicted hunks
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H403" || exit 1
export PRECHECK_ORDER=after
S=/Users/ueli/semio-wave-sp/1206/RS78
id=${1:?id}
rm -rf "${S:?}/${id:?}" "${S:?}/${id:?}.conflicts"
python3 ../RS77-rebase2.py queue.txt $id $S/$id 2>&1 | tail -30
for f in $(cat $S/$id.conflicts); do echo "## $f"; python3 ../RS77-hunks.py "$S/$id/tree/$f" | cut -c1-${2:-1000}; done
