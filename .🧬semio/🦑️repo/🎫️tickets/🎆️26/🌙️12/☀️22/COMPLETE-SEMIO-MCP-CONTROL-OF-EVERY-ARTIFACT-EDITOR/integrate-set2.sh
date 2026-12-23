#!/bin/sh
# 🧩️ The one integration turn of set 2 (integrate-set2.py): queue it as
# NATIVE_FIRST=1 NATIVE_NEXT=0 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/integrate-set2.sh"
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
export NATIVE_FIRST=1 NATIVE_MEMORY=2600
exec python3 -u "$T/integrate-set2.py"
