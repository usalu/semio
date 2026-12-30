#!/bin/sh
# 🕳️ Returns the free blocks of the idle build image p871e8 to the disk (about a minute): zero-fills its free space, detaches, punches the zero ranges (blocks the image already holds cost nothing when filled, only its growth does), lets the mount keeper attach it again.
cd "$(dirname "$0")/../../../../../../.." || exit 0; T="$(cd "$(dirname "$0")" 2>/dev/null && pwd || true)"
M=.cache/b/r/m/u/l/p871e8; I="$PWD/.cache/b/r/s/p871e8/fixed.dmg"
used=$(df -m "$M" | awk 'END{print $3}'); held=$(du -sxm "$I" | cut -f1); [ $((held-used)) -ge 2000 ] || { echo "image: $held MB for $used MB, nothing to return"; exit 0; }
users() { ps axo pid=,command= | LC_ALL=C grep -E '^ *[0-9]+ [^ ]*bin/cargo (test|build) .*norm-frozen|^ *[0-9]+ [^ ]*/l/p871e8/debug/build/|--out-dir [^ ]*/l/p871e8/' | cut -c1-140; }
tries=0; while [ -n "$(users)" ] && [ "$tries" -lt 20 ]; do sleep 3; tries=$((tries+1)); done
[ -z "$(users)" ] || { echo "image busy: $(users | head -2 | tr '\n' ';')"; exit 0; }
keeper=$(ps axo pid=,command= | awk '/lane-mount-watch\.sh/ && $2=="sh"{print $1}'); [ -n "$keeper" ] || { echo "no mount keeper, skipped"; exit 0; }
kill -STOP $keeper; trap 'kill -CONT $keeper' EXIT INT TERM
n=$(( $(df -m "$M" | awk 'END{print $4}') - 300 )); growth=$(( $(df -m "$M" | awk 'END{print $2}') - held )); room=$(( $(df -m /System/Volumes/Data | awk 'END{print $4}') - 15000 )); [ "$growth" -le "$room" ] || n=$((n-growth+room)); [ "$n" -gt 500 ] || { echo "disk too full to zero-fill"; exit 0; }; dd if=/dev/zero of="$M/.zero-fill" bs=1m count=$n 2>/dev/null; sync; rm -f "$M/.zero-fill"; sync; sleep 2
D=$(mount | LC_ALL=C sed -n "s#^\(/dev/disk[0-9s]*\) on .*/m/u/l/p871e8 (.*#\1#p"); for try in 1 2 3 4 5 6; do hdiutil detach "$D" >/dev/null 2>&1; mount | grep -q 'l/p871e8 ' || break; sleep 5; done
if ! mount | grep -q 'l/p871e8 ' && ! hdiutil info | grep -q 'p871e8/fixed'; then .venv/bin/python -I "$1" "$I"; else echo "image stayed attached"; fi
kill -CONT $keeper; trap - EXIT INT TERM
tries=0; while [ "$tries" -lt 30 ] && ! mount | grep -q 'l/p871e8 '; do sleep 2; tries=$((tries+1)); done; df -m /System/Volumes/Data | awk 'END{print "disk: "$4" MB free"}'
