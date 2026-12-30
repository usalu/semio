#!/usr/bin/env bash
# 🔁️ Once the vcs package has its result: stops the running queue, drops the native test target and runs the repeats in the coordinator's order.
T=$(cd "$(dirname "$0")" && pwd); D=/private/tmp/claude-501/s/068211072079/tests-f; S=/private/tmp/claude-501/s/068211072079/scratchpad
until grep -q 'RESULT semio-s-artifact-vcs-vcs-editor' $D/suite.log; do sleep 5; done
tree() { for c in $(ps axo pid,ppid | awk -v p=$1 '$2==p{print $1}'); do tree $c; echo $c; done; }
for p in $(ps axo pid,command | grep -E '[n]ative-suite-queue' | grep -v 'zsh -c' | awk '{print $1}'); do kill $(tree $p) $p 2>/dev/null; done
sleep 5; rm -rf $S/block-build-lane/b $S/block-build-lane/t; df -g /private/tmp | tail -1 | awk '{print $4" GiB free after dropping the test target"}'
mkdir -p $D/first-pass; cp -n $D/native-test-*.log $D/first-pass/ 2>/dev/null
cd /Users/ueli/Documents/semio; exec python3 -u "$T/🏗️native-suite-queue.py" semio-s-artifact-block-3d-editor semio-s-artifact-block-5d-editor semio-s-artifact-block-3d-editor-modes semio-s-artifact-block-3d semio-s-artifact-block-5d semio-s-artifact-block-2d semio-s-plugin-block-hubs semio-s-artifact-block-5d-editor-tests semio-ui-contract
