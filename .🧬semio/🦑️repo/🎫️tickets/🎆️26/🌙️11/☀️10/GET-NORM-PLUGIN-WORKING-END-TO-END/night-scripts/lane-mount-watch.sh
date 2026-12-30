# keeps lane p871e8 mounted while storagekitd is wedged: ends a hung diskutil attach, attaches with hdiutil, mounts with owners
cd /Users/ueli/Documents/semio; M="$PWD/.cache/b/r/m/u/l/p871e8"; I="$PWD/.cache/b/r/s/p871e8/fixed.dmg"
dev() { hdiutil info 2>/dev/null | sed -n '/p871e8\/fixed/,/=====/p' | grep 41504653 | awk '{print $1}' | head -1; }
while :; do
  if ! mount | grep -q 'l/p871e8 '; then
    sleep 3
    if ! mount | grep -q 'l/p871e8 '; then
      ps axo pid,etime,command | grep -E '^ *[0-9]+ +[0-9:-]+ /usr/sbin/diskutil .*p871e8' | while read p e c; do case "$e" in 00:0?) ;; *) kill -TERM "$p" && echo "$(date +%T) ended hung $p after $e";; esac; done
      d="$(dev)"; hung=$(ps axo command | grep -cE '^/usr/sbin/diskutil .*p871e8')
      if [ -z "$d" ] && [ "$hung" -eq 0 ] && [ -f "$I" ]; then hdiutil attach -nomount -nobrowse "$I" >/dev/null 2>&1; d="$(dev)"; echo "$(date +%T) attached ${d:-nothing}"; fi
      [ -n "$d" ] && ! mount | grep -q 'l/p871e8 ' && { mkdir -p "$M"; /sbin/mount -t apfs -o nobrowse,nodev,nosuid,owners "$d" "$M" && echo "$(date +%T) mounted $d"; }
    fi
  fi
  sleep 2
done
