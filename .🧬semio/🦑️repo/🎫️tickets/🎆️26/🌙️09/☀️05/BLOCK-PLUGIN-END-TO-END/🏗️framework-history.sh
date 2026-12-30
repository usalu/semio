#!/usr/bin/env bash
# 📜️ After the repeats: the own tests of the framework crates behind Block's history and versions, one package per grant.
T=$(cd "$(dirname "$0")" && pwd); D=/private/tmp/claude-501/s/068211072079/tests-f
until [ "$(grep -c 'SUITE DONE\|STOP:' $D/suite.log)" -gt "$1" ]; do sleep 10; done
tail -1 $D/suite.log | grep -q 'SUITE DONE' || { echo "repeats stopped early: $(tail -1 $D/suite.log)"; exit 1; }
cd /Users/ueli/Documents/semio; exec python3 -u "$T/🏗️native-suite-queue.py" semio-os-vcs semio-os-vcs-tests semio-os-vcs-history-page-stack semio-os-vcs-entity-identity semio-os-history semio-os-history-codec semio-os-history-identity semio-os-history-record-decode semio-os-history-record-decode-tests semio-os-history-file-decode-tests semio-os-history-schema semio-os-store-space-history semio-plugin-instance-history semio-plugin-job-child-vcs
