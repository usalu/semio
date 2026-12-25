#!/bin/zsh
# 🧹️ Removes everything that belongs to one frozen serving copy in ~/.cache/semio-wfc: its processes, disk images, short-base folder, per-checkout entries and the copy.
# Usage: serve-frozen-remove.sh <serve|serve2> [--dry-run]
# Every deleted path is written out literally. The package caches in serve-seed go with the last serving copy.
# The shared unit cache ~/.cache/semio/cas, the runtimes, the frozen test copies `tree` and `tree2` and the live checkout are not touched.
export LC_ALL=en_US.UTF-8
live=/Users/ueli/Documents/semio
name=$1; dry=; [ "$2" = --dry-run ] && dry=1
case $name in
  serve)  copy=/Users/ueli/.cache/semio-wfc/serve ;;
  serve2) copy=/Users/ueli/.cache/semio-wfc/serve2 ;;
  *) print "usage: serve-frozen-remove.sh <serve|serve2> [--dry-run]" >&2; exit 2 ;;
esac
[ $# = 1 ] || { [ $# = 2 ] && [ -n "$dry" ] } || { print "usage: serve-frozen-remove.sh <serve|serve2> [--dry-run]" >&2; exit 2 }
die() { print -r -- "refused: $1" >&2; exit 1 }
digest() { printf %s "$1" | shasum -a 256 | cut -c1-$2 }
cd /
[ "${copy:A}" = "$copy" ] || die "$copy is reached through a link"
short=$HOME/.l/$(digest "$copy" 4); id=$(digest "$copy" 12)
case "$name $short $id" in "serve $HOME/.l/508d 508d18bfedef"|"serve2 $HOME/.l/5d35 5d355502204e") ;; *) die "the paths written below do not belong to $copy" ;; esac

pids() {
  { lsof -a -d cwd -Fpn 2>/dev/null | awk -v c="$copy" '/^p/{p=substr($0,2)} /^n/{n=substr($0,2); if (n==c || index(n,c"/")==1) print p}'
    ps -axo pid=,command= | awk -v c="$copy/" -v s="$short/" 'index($0,c) || index($0,s) {print $1}'
  } | sort -u | while read -r pid; do
    [ "$pid" = $$ ] && continue
    case "$(ps -o comm= -p "$pid" 2>/dev/null)" in *zsh|*bash|*awk|*ps|"") ;; *) print $pid ;; esac
  done
}
for signal in TERM KILL; do
  found=($(pids)); [ ${#found} = 0 ] && break
  for pid in $found; do print -r -- "stop $signal $pid $(ps -o command= -p $pid | cut -c1-140)"; [ -n "$dry" ] || kill -$signal $pid 2>/dev/null; done
  [ -n "$dry" ] && break
  sleep 10
done

mounts() { mount | sed -n 's/^.* on \(.*\) (.*)$/\1/p' | while IFS= read -r point; do case "$point" in "$copy/"*|"$short/"*) print -r -- "$point" ;; esac; done | awk '{print length($0) "\t" $0}' | sort -rn | cut -f2- }
devices() {
  hdiutil info | awk -v c="$copy/" -v s="$short/" '/^image-path/{sub(/^image-path[ \t]*:[ \t]*/,""); mine=(index($0,c)==1 || index($0,s)==1); next} /^=+$/{mine=0} mine && /^\/dev\/disk[0-9]+[ \t]/{print $1; mine=0}'
}
mounts | while IFS= read -r point; do
  print -r -- "detach $point"; [ -n "$dry" ] || hdiutil detach "$point" >/dev/null || die "could not detach $point"
done
for device in ${(f)"$(devices)"}; do
  print -r -- "detach $device"; [ -n "$dry" ] || hdiutil detach "$device" >/dev/null 2>&1
done
[ -n "$dry" ] || { [ -z "$(mounts)$(devices)" ] || die "images of the copy are still attached" }

[ -e "/Users/ueli/Library/Application Support/semio/service-jobs/tech.semio.repo.probe.$id.plist" ] && { print "unload probe job $id"; [ -n "$dry" ] || launchctl bootout gui/$UID/tech.semio.repo.probe.$id 2>/dev/null }
erase() {
  [ -e "$1" ] || [ -L "$1" ] || return 0
  print -r -- "remove $1"
  [ -z "$dry" ]
}
case $name in
  serve)
    erase "/Users/ueli/Library/Application Support/semio/service-jobs/tech.semio.repo.probe.508d18bfedef.plist" && rm -f -- "/Users/ueli/Library/Application Support/semio/service-jobs/tech.semio.repo.probe.508d18bfedef.plist"
    erase "/Users/ueli/Library/Application Support/semio/access/508d18bfedef" && rm -rf -- "/Users/ueli/Library/Application Support/semio/access/508d18bfedef"
    erase /Users/ueli/Library/Caches/semio/implementation-epochs/508d18bfedef3410.tsv && rm -f -- /Users/ueli/Library/Caches/semio/implementation-epochs/508d18bfedef3410.tsv
    erase /Users/ueli/.l/508d && rm -rf -- /Users/ueli/.l/508d
    erase /Users/ueli/.cache/semio-wfc/serve && rm -rf -- /Users/ueli/.cache/semio-wfc/serve ;;
  serve2)
    erase "/Users/ueli/Library/Application Support/semio/service-jobs/tech.semio.repo.probe.5d355502204e.plist" && rm -f -- "/Users/ueli/Library/Application Support/semio/service-jobs/tech.semio.repo.probe.5d355502204e.plist"
    erase "/Users/ueli/Library/Application Support/semio/access/5d355502204e" && rm -rf -- "/Users/ueli/Library/Application Support/semio/access/5d355502204e"
    erase /Users/ueli/Library/Caches/semio/implementation-epochs/5d355502204e3179.tsv && rm -f -- /Users/ueli/Library/Caches/semio/implementation-epochs/5d355502204e3179.tsv
    erase /Users/ueli/.l/5d35 && rm -rf -- /Users/ueli/.l/5d35
    erase /Users/ueli/.cache/semio-wfc/serve2-sync.json && rm -f -- /Users/ueli/.cache/semio-wfc/serve2-sync.json
    erase /Users/ueli/.cache/semio-wfc/serve2 && rm -rf -- /Users/ueli/.cache/semio-wfc/serve2 ;;
esac
if [ ! -e /Users/ueli/.cache/semio-wfc/serve ] && [ ! -e /Users/ueli/.cache/semio-wfc/serve2 ]; then
  erase /Users/ueli/.cache/semio-wfc/serve-seed && rm -rf -- /Users/ueli/.cache/semio-wfc/serve-seed
fi
