#!/bin/sh
# Runs the Play release prerequisites live, then the frozen release build, each owner-only (--exclude-dependencies).
cd /Users/ueli/Documents/semio || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/PLAY-SEMIO-TECH-STATIC-RELEASE-DEPLOY/🗑️generated"
for t in workspace:deps-wasm @semio-tech/plugin-registry:generate @semio-tech/assets:build; do
  echo "=== prerequisite $t $(date)"
  SEMIO_OFFLOAD=never repo run "$t" --configuration=release --exclude-dependencies --source=live --lang=en || { echo "PREREQ FAILED $t"; exit 1; }
done
echo "=== release build $(date)"
SEMIO_OFFLOAD=never repo run @semio-tech/semio-tech-play:build --configuration=release --source=snapshot --exclude-dependencies --lang=en
echo "=== release exit $? $(date)"
