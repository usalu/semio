#!/bin/sh
# 🏁️ site-final.sh [--wait] [--since HH:MM] [cores folder]: the publishable site with all five norm cores. Transpiles every core that has arrived and is new, one at a time under a booking, and once all five are transpiled assembles, checks and serves ~/norms-web/.out/norms/site-final-5 on port 8794. With --wait every newly arrived core also gets a partial site of the norms so far: site-partial-<n> on port 878<n>; the previous one is removed once the new one is served. A failed assembly is tried again on the next look. One command at the end does everything; earlier calls take the transpiling off the end.
# ⏳️ --wait looks every 30 s until all five are there. --since ignores core files older than that time of today (trial cores of an earlier state).
# 📦️ A core counts once <component>.json beside the cores folder names its size (web-core.sh writes it after the copy). Engines and fonts must have been built (site-build.sh).
# 💽️ Stops with exit 4 below FLOOR_MB (15200) of free disk.
# @see ./site-build.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
tree=${SITE_TREE:-$HOME/norms-web}
wait= since= cores=
while [ $# -gt 0 ]; do case $1 in --wait) wait=1; shift ;; --since) since=$2; shift 2 ;; *) cores=$1; shift ;; esac; done
cores=${cores:-$HOME/norms-web-cores}
names="norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural"
marks="$tree/.out/norms/final" logs="$here/🗑️generated"
mkdir -p "$marks" "$logs"
floor=${FLOOR_MB:-15200}
room() { have=$(df -k "$HOME" | awk 'END{printf "%d", $4*1024/1e6}'); [ "$have" -ge "$floor" ] || { echo "[site-final] stopped: $have MB free, below $floor MB, before $1"; exit 4; }; }
server() { ps -axo pid=,command= | awk -v port="$1" '/[s]ite-serve[.]py/ && $NF == port {print $1}'; }
# 🛰️ Assembles the norms in $2 (empty: all) into site folder $1 and serves it on port $3.
publish() {
  room "assembling $1"
  log="$logs/final-$1.log"
  SEMIO_NORMS_SITE="$1" sh "$here/booked.sh" 3000 4 sh "$here/site-build.sh" "$cores" ${2:+--only "$2"} --force registry bundle assemble check > "$log" 2>&1 || { grep -v '^ *[0-9]* |' "$log" | grep 'error\|holds\|missing\|unresolved\|limit' | head -30; echo "[site-final] $1: assembly or check failed, see $log" >&2; return 1; }
  site="$tree/.out/norms/$1"
  [ -z "$(server "$3")" ] || kill $(server "$3")
  nohup python3 -I "$here/site-serve.py" "$site" "$3" > "$logs/serve-$3.log" 2>&1 < /dev/null &
  sleep 2
  [ -n "$(server "$3")" ] || { echo "[site-final] $1: port $3 did not start, see $logs/serve-$3.log" >&2; return 1; }
  echo "[site-final] served http://127.0.0.1:$3/ $1: $(du -sh "$site" | cut -f1), $(find "$site" -type f | wc -l | tr -d ' ') files, largest $(find "$site" -type f -exec stat -f %z {} + | sort -rn | head -1) bytes, modules $(grep -o '"pluginId":"[^"]*"' "$site/🔌️plugin-modules/🧾️catalog.json" | cut -d'"' -f4 | tr '\n' ' ')$(date +%T)"
}
partials=0 pending=
for folder in "$tree"/.out/norms/site-partial-*; do n=${folder##*-}; [ ! -d "$folder" ] || [ "$n" -le "$partials" ] || partials=$n; done
[ -z "$since" ] || touch -t "$(date +%Y%m%d)$(echo "$since" | tr -d :)" "$marks/since"
[ -n "$since" ] || rm -f "${marks:?}/since"

while :; do
  missing= arrived= new=
  for name in $names; do
    core="$cores/semio_hub_$(echo "$name" | tr - _)_component.wasm" record="$cores/$name.json"
    if [ ! -f "$core" ] || { [ -f "$marks/since" ] && [ ! "$core" -nt "$marks/since" ]; } || ! grep -q "\"bytes\":$(stat -f %z "$core" 2>/dev/null)," "$record" 2>/dev/null; then missing="$missing $name"; continue; fi
    arrived="${arrived:+$arrived,}$name"
    state=$(stat -f '%z %m' "$core")
    [ "$(cat "$marks/$name" 2>/dev/null)" != "$state" ] || continue
    [ "$(cat "$marks/$name.failed" 2>/dev/null)" != "$state" ] || { missing="$missing $name"; arrived=${arrived%$name}; arrived=${arrived%,}; continue; }
    room "transpiling $name"
    echo "[site-final] $name: transpiling $(stat -f %z "$core") bytes, $(date +%T)"
    log="$logs/final-$name.log" began=$(date +%s)
    sh "$here/booked.sh" 1500 2 /usr/bin/time -l sh "$here/site-build.sh" "$cores" --only "$name" --force modules > "$log" 2>&1 || { grep -v '^ *[0-9]* |' "$log" | grep -i 'error' | head -20; echo "[site-final] $name: transpile failed, see $log" >&2; echo "$state" > "$marks/$name.failed"; missing="$missing $name"; arrived=${arrived%$name}; arrived=${arrived%,}; continue; }
    grep -q "$name: transpiling" "$log" || { echo "[site-final] $name: nothing was transpiled, see $log" >&2; echo "$state" > "$marks/$name.failed"; missing="$missing $name"; arrived=${arrived%$name}; arrived=${arrived%,}; continue; }
    echo "$state" > "$marks/$name"
    new=1
    echo "[site-final] $name: transpiled in $(($(date +%s) - began)) s, peak $(awk '/maximum resident set size/ && $1 > m {m = $1} END {printf "%d", m/1048576}' "$log") MB"
  done
  [ -n "$missing" ] || break
  [ -n "$wait" ] || { echo "[site-final] not assembled, still missing:$missing"; exit 3; }
  [ -z "$new" ] || pending=1
  if [ -n "$pending" ] && publish "site-partial-$((partials + 1))" "$arrived" $((8781 + partials)); then
    pending= partials=$((partials + 1)) old=$((partials - 1))
    if [ "$old" -ge 1 ]; then [ -z "$(server $((8780 + old)))" ] || kill $(server $((8780 + old))); rm -rf "${tree:?}/.out/norms/site-partial-${old:?}"; fi
  fi
  sleep 30
done

echo "[site-final] all five transpiled, assembling $(date +%T)"
publish site-final-5 "" 8794
