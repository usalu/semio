#!/bin/sh
# 🔁️ Checks a list of crates again and again, each round as soon as sources changed since the last one began: rust-plugin-loop.sh <log-prefix> <Cargo.toml> <package-list> [first-round]; CHECK_TARGETS=--lib leaves the tests out (then test dependencies that are missing in this checkout do not matter); never restart a waiting round, its waiting time is what admits it on a full host
here=$(cd "$(dirname "$0")" && pwd); cd /Users/ueli/Documents/semio || exit 2; export SEMIO_REMOTE_CACHE_UPLOAD=false
prefix=$1; manifest=$2; list=$3; round=${4:-1}; logs="$here/🗑️generated/rust-local"; mkdir -p "$logs"
packages=$(sed 's/^/-p /' "$here/$list" | tr '\n' ' ')
changed() { find 🧰️framework ✏️s \( -name node_modules -o -name target -o -name '🗑️generated' \) -prune -o -type f \( -name '*.rs' -o -name 'Cargo.toml' \) -newer "$1" -print 2>/dev/null | head -1; }
while :; do
  log="$logs/$prefix$round.log"; stamp="$logs/$prefix$round.start"; touch "$stamp"; echo "START $(date '+%H:%M:%S')" > "$log"
  repo cargo --store=shared --configuration=prototype --parallelism=1 --offload=never --language=en -- check ${CHECK_TARGETS:---tests} --keep-going --manifest-path "$manifest" $packages >> "$log" 2>&1
  code=$?; echo "EXIT $code $(date '+%H:%M:%S')" >> "$log"
  [ "$code" = 0 ] && break
  until [ -n "$(changed "$stamp")" ]; do sleep 5; done
  round=$((round+1))
done
