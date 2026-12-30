#!/bin/zsh
# 🏗️ Builds the glTF components, then the site candidate; one status line per stage in 🗑️generated/release.status.
T=${0:A:h}
G=$T/🗑️generated
cd ${T%%/.🧬semio/*}
export SEMIO_LANGUAGE=en
S=$G/release.status
echo "START $(date +%H:%M:%S)" > $S
repo ./📜️script.ts dev browser-describe stdio stdio-mesh > $G/describe.log 2>&1
r=$?
echo "COMPONENTS exit $r $(date +%H:%M:%S)" >> $S
if [ $r = 0 ]; then
  $T/build-candidate.sh >> $S 2>&1
  echo "CANDIDATE exit $? $(date +%H:%M:%S)" >> $S
fi
echo "END $(date +%H:%M:%S)" >> $S
