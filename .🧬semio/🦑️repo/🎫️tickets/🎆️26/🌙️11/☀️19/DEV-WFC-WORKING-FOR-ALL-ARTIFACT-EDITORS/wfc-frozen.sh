#!/bin/zsh
# 🧊️ Runs cargo for one wfc artifact on a frozen copy of the framework, so that changes arriving from other machines cannot break a run.
# The wfc folder stays live: the artifact and the shared wfc parts are synced into the copy before each run, lock files excluded.
# Usage: wfc-frozen.sh <log> <artifact folder name | engine> <subcommand> [arguments…]      e.g. wfc-frozen.sh check.log 🧱️grid3d check --workspace --all-targets --keep-going
export LC_ALL=en_US.UTF-8
here=${0:A:h}; live=/Users/ueli/Documents/semio; tree=$HOME/.cache/semio-wfc/tree; plugin=✏️s/🔌️plugins/🀄️wfc
log=$1 name=$2; shift 2
[ -d "$tree/$plugin" ] || { echo "no frozen copy at $tree"; exit 1; }
for part in ⚙️engine 🪶️sqlite 🏭️bridge 🧪️tests; do [ -d "$live/$plugin/$part" ] && rsync -a --delete --exclude Cargo.lock --exclude node_modules --exclude .cache "$live/$plugin/$part/" "$tree/$plugin/$part/"; done
if [ "$name" = engine ]; then manifest="$tree/$plugin/Cargo.toml"
else
  [ -d "$live/$plugin/🗿️artifacts/$name" ] || { echo "unknown artifact $name"; exit 1; }
  rsync -a --delete --exclude Cargo.lock --exclude node_modules --exclude .cache "$live/$plugin/🗿️artifacts/$name/" "$tree/$plugin/🗿️artifacts/$name/"
  manifest="$tree/$plugin/🗿️artifacts/$name/Cargo.toml"
fi
cd "$live" && exec "$here/wfc-cargo.sh" "$log" "$manifest" "$@"
