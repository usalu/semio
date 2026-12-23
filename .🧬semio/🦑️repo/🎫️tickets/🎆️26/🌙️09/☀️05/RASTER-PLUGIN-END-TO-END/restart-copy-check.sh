#!/usr/bin/env bash
here="$(cd "$(dirname "$0")" && pwd)"
for loop in $(ps -Ao pid,ppid,command | grep 'check-raster-workspace.sh' | grep -vE 'grep|zsh' | awk '$2==1{print $1}'); do
  children=$(pgrep -P "$loop"); kill -TERM "$loop"; for child in $children; do kill -TERM "$child"; done
done
for _ in $(seq 1 40); do pgrep -f 'cargo check -j 1 --workspace' > /dev/null || break; sleep 1; done
cd "$here/../../../../../../.." || exit 2
repo cargo --store=shared --configuration=prototype -- update --workspace --offline --manifest-path "$1/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml" 2>&1 | grep -E '^ +(Locking|Adding|Removing)|^error|No such' | cut -c1-180
nohup bash "$here/check-raster-workspace.sh" "$1" > "$2" 2>&1 &
