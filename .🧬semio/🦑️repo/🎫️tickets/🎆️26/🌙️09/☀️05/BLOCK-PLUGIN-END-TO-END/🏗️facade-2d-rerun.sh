#!/usr/bin/env bash
# 🔁️ Reruns the 2D facade after the framework history packages.
T=$(cd "$(dirname "$0")" && pwd); D=/private/tmp/claude-501/s/068211072079/tests-f
until [ "$(grep -c 'RESULT semio-plugin-job-child-vcs' $D/suite.log)" -gt 0 ]; do sleep 15; done; sleep 20
cd /Users/ueli/Documents/semio; exec python3 -u "$T/🏗️native-suite-queue.py" semio-s-artifact-block-2d
