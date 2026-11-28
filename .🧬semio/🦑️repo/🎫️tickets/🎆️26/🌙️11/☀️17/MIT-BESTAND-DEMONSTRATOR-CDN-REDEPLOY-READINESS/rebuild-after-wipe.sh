#!/usr/bin/env bash
# Rebuilds the release modules whose receipts and stage proofs were lost on 2026-11-28, after the running Energy queue ends.
cd "$(dirname "$0")"
while pgrep -f 'native-queue.sh energy' >/dev/null; do sleep 30; done
JOBS=1 bash native-queue.sh cad demonstrator flow gis playbook procedural process puzzle sourcing stdio cad-extension-aec-building-energy cad-extension-aec-building-structure cad-extension-spatial-shape flow-extension-list flow-extension-logic flow-extension-math flow-extension-primitive flow-extension-text playbook-module-procedural process-extension-concrete process-extension-metal process-extension-robotic process-extension-wood sourcing-module-beams sourcing-module-slabs sourcing-module-windows 
