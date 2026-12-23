#!/bin/zsh
# 🧹️ Removes everything that belongs to the frozen serving copy ~/.cache/semio-wfc/serve: its processes, disk images, short-base folder, per-checkout entries and the copy.
# Usage: serve-frozen-remove.sh [--dry-run]
# The shared unit cache ~/.cache/semio/cas, the runtimes, the frozen test copy `tree` and the live checkout are not touched.
export LC_ALL=en_US.UTF-8
live=/Users/ueli/Documents/semio; copy=$HOME/.cache/semio-wfc/serve; seed=$HOME/.cache/semio-wfc/serve-seed
dry=; [ "$1" = --dry-run ] && dry=1
[ $# = 0 ] || [ -n "$dry" ] || { print "usage: serve-frozen-remove.sh [--dry-run]" >&2; exit 2 }
die() { print -r -- "refused: $1" >&2; exit 1 }
digest() { printf %s "$1" | shasum -a 256 | cut -c1-$2 }
cd /
[ "${copy:A}" = "$copy" ] || die "$copy is reached through a link"
short=$HOME/.l/$(digest "$copy" 4); id=$(digest "$copy" 12); epoch=$(digest "$copy" 16)
[ "$short" != "$HOME/.l/$(digest "$live" 4)" ] && [ "$id" != "$(digest "$live" 12)" ] || die "the copy and the live checkout share a hash"

own() {
  local item=$1 real=${1:A}
  for candidate in "$item" "$real"; do
    case "$candidate/" in "$live/"*|*"$(digest "$live" 12)"*|"$HOME/.l/$(digest "$live" 4)/"*) return 1 ;; esac
    case "$live/" in "$candidate/"*) return 1 ;; esac
  done
  case "$item" in "$seed"|"$seed/"*|"$copy"|"$copy/"*|"$short"|"$short/"*|*"$id"*) return 0 ;; esac
  return 1
}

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
  own "$point" || die "foreign mount $point"
  print -r -- "detach $point"; [ -n "$dry" ] || hdiutil detach "$point" >/dev/null || die "could not detach $point"
done
for device in ${(f)"$(devices)"}; do
  print -r -- "detach $device"; [ -n "$dry" ] || hdiutil detach "$device" >/dev/null 2>&1
done
[ -n "$dry" ] || { [ -z "$(mounts)$(devices)" ] || die "images of the copy are still attached" }

job="$HOME/Library/Application Support/semio/service-jobs/tech.semio.repo.probe.$id.plist"
[ -e "$job" ] && { print -r -- "unload $job"; [ -n "$dry" ] || launchctl bootout gui/$UID/tech.semio.repo.probe.$id 2>/dev/null }
for item in "$job" "$HOME/Library/Application Support/semio/access/$id" "$HOME/Library/Caches/semio/implementation-epochs/$epoch.tsv" "$short" "$copy" "$seed"; do
  [ -e "$item" ] || [ -L "$item" ] || continue
  own "$item" || die "not a path of the copy: $item"
  print -r -- "remove $item"
  [ -n "$dry" ] || rm -rf -- "$item"
done
