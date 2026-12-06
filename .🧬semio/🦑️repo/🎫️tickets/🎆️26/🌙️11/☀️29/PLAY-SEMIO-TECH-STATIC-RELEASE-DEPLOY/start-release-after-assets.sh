#!/bin/sh
# Waits for the running assets:build prerequisite, then starts the frozen Play release build owner-only.
cd /Users/ueli/Documents/semio || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/PLAY-SEMIO-TECH-STATIC-RELEASE-DEPLOY/🗑️generated"
while pgrep -f "assets:build" >/dev/null; do sleep 10; done
echo "=== release build $(date)"
SEMIO_OFFLOAD=never repo run @semio-tech/semio-tech-play:build --configuration=release --source=snapshot --exclude-dependencies --lang=en
echo "=== release exit $? $(date)"
