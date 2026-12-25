#!/bin/zsh
# 🧊️ Runs cargo for one wfc artifact on a frozen copy of the framework, so that changes arriving from other machines cannot break a run.
# The wfc folder stays live: the artifact and the shared wfc parts are synced into the copy before each run, lock files excluded.
# WFC_TREE=tree2 uses the copy of the current framework (24 December) instead of the one of 23 December, 09:54.
# WFC_ROOT=copy roots repo in the copy, so no run touches the shared network store; the copy has its own, cold build store (default: the live project).
# A run never starts the background reinstall of repo, which can rename the live build store (blocker g1-m20-541).
# wfc3d keeps its scene file of 06:29 in the copy: the live one names a colour field that the live framework got on 24 December, 06:11, and the copy does not have.
# Usage: wfc-frozen.sh <log> <artifact folder name | engine> <subcommand> [arguments…]      e.g. wfc-frozen.sh check.log 🧱️grid3d check --workspace --all-targets --keep-going
export LC_ALL=en_US.UTF-8 SEMIO_REPO_SELF_REINSTALL=off
here=${0:A:h}; live=/Users/ueli/Documents/semio; tree=$HOME/.cache/semio-wfc/${WFC_TREE:-tree}; plugin=✏️s/🔌️plugins/🀄️wfc
log=$1 name=$2; shift 2
[ -d "$tree/$plugin" ] || { echo "no frozen copy at $tree"; exit 1; }
for part in ⚙️engine 🪶️sqlite 🏭️bridge 🧪️tests; do [ -d "$live/$plugin/$part" ] && rsync -a --delete --exclude Cargo.lock --exclude node_modules --exclude .cache "$live/$plugin/$part/" "$tree/$plugin/$part/"; done
if [ "$name" = engine ]; then manifest="$tree/$plugin/Cargo.toml"
else
  [ -d "$live/$plugin/🗿️artifacts/$name" ] || { echo "unknown artifact $name"; exit 1; }
  held=(); [ "$name" = 🧊️3d ] && held=(--exclude '🧊️preview/🧱️scene/🦀️.rs')
  rsync -a --delete "${held[@]}" --exclude Cargo.lock --exclude node_modules --exclude .cache "$live/$plugin/🗿️artifacts/$name/" "$tree/$plugin/🗿️artifacts/$name/"
  manifest="$tree/$plugin/🗿️artifacts/$name/Cargo.toml"
fi
[ "$WFC_ROOT" = copy ] && export WFC_REPO=$tree
cd "$live" && exec "$here/wfc-cargo.sh" "$log" "$manifest" "$@"
