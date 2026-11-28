#!/bin/sh
# usage: publish-energy-after-chain.sh   (waits for the running publish-chain.sh, installs publish-chain.sh.next, then reruns energy, structural and the strict sweep)
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
while pgrep -f "publish-chain.sh$" >/dev/null; do sleep 30; done
[ -f "$T/publish-chain.sh.next" ] && mv "$T/publish-chain.sh.next" "$T/publish-chain.sh"
SEMIO_CHAIN_ONLY="energy structural sweep" exec sh "$T/publish-chain.sh"
