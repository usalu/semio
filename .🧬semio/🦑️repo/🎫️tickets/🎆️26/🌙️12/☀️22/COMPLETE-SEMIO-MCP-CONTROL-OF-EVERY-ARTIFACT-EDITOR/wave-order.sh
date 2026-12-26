#!/bin/sh
# 🧭️ Prints the order of the model wave, one line: the kinds whose assembly is unproven first, then the order that shares the most units, then process and sourcing: sh wave-order.sh
cd /Users/ueli/Documents/semio || exit 1
T="$(dirname "$0")"
B="$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
# draw builds the lean shared units, note follows as a second time lean (the comparison), then the other lean packages (the kinds with an unproven assembly first), then the heavy ones
first="draw norm-eurocode playbook-module-procedural stdio-bim space layout flow"
last="process sourcing"
order="$("$B" "$T/native-models.mjs" estimate | sed -n 's/^ *[0-9]* \([a-z0-9-]*\): .*/\1/p' | tr '\n' ' ')"
rest=""; for plugin in $order; do case " $first $last " in *" $plugin "*) ;; *) rest="$rest $plugin";; esac; done
all="$first$rest $last"
weights="$("$B" "$T/native-models.mjs" reserve $all)"
lean=""; heavy=""
for plugin in $all; do
  if printf '%s\n' "$weights" | grep -qx "reserve $plugin 3072"; then lean="$lean $plugin"; else heavy="$heavy $plugin"; fi
done
set -- $lean
[ "$1" = draw ] || { echo "draw is not the first lean package" >&2; exit 1; }
shift
echo "draw note-lean $* |$heavy"
