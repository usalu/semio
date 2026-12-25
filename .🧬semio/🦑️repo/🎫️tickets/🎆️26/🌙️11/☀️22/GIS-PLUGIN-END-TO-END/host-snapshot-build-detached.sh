#!/bin/sh
# 📸️ host-snapshot-build-detached.sh <log> [--snapshot=last]: builds the MCP host from one immutable source snapshot, so edits arriving during the build never restart it.
cd "$(dirname "$0")/../../../../../../.." || exit 1
log="$1"; shift
SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never repo run @semio-tech/framework-os-mcp-rs:build --source=snapshot --exclude-dependencies "$@" > "$log" 2>&1
echo "exit=$?" >> "$log"
