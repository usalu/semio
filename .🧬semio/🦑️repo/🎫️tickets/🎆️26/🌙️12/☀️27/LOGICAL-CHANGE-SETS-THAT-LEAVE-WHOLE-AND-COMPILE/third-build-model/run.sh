#!/bin/sh
D=/private/tmp/claude-501/s/721204036117/scratchpad/third-build-model
W='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/../FAST-LANDINGS-AND-TESTS/hub-calm.py'
cd $D
gate(){ python3 -I "$W" wait 240 || { echo "not calm, gave up"; exit 1; }; }
if [ ! -f rows.bin ]; then gate; echo "== extract"; nice -n 19 python3 -I $D/extract.py $D/rows.bin 1397857; fi
if [ ! -f rows.real ]; then gate; nice -n 19 python3 -I $D/reshape.py || exit 1; fi
for a in "1 0" "2 0" "3 0" "1 1" "3 2"; do gate; echo "== run $a $(date +%T) load $(sysctl -n vm.loadavg)"; nice -n 19 ./model rows.real $a; done
gate; echo "== today, space efficient, no large cache"; MallocSpaceEfficient=1 MallocLargeCache=0 nice -n 19 ./model rows.real 1 0
gate; echo "== today side, space efficient, no large cache"; MallocSpaceEfficient=1 MallocLargeCache=0 nice -n 19 ./model rows.real 1 1
echo ALL DONE
