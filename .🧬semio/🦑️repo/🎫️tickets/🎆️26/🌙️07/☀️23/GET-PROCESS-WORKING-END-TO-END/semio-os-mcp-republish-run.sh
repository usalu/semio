#!/bin/zsh
# 🚀 Waits for an idle host (no rustc), builds semio-os-mcp once, then probes. Logs: 🗑️generated/mcp-run-*.log
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; G=$T/🗑️generated; cd $R
while pgrep -x rustc >/dev/null; do sleep 2; done
repo run @semio-tech/framework-os-mcp-rs:build > $G/mcp-run-build.log 2>&1; echo "build rc=$?" > $G/mcp-run-status.log
python3 $T/semio-os-mcp-launch-probe.py 300 > $G/mcp-run-probe.log 2>&1; echo "probe rc=$?" >> $G/mcp-run-status.log
