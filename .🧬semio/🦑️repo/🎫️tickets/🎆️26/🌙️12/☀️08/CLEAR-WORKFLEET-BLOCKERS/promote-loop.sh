#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
R=/Users/ueli/.local/share/semio/repo/g/522d61eba0fd8a00a7d657701f1ece9e9d29daa659825ab0dc779ef0a491af30/repo
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/gp"
i=0
while [ $i -lt 40 ]; do
  i=$((i+1))
  SEMIO_REPO_SEAL=promote $R exec -- true > $G/promote-loop.last 2>&1
  code=$?
  echo "$(date +%T) try $i exit $code" >> $G/promote-loop.log
  [ $code -eq 0 ] && break
  sleep 150
done
