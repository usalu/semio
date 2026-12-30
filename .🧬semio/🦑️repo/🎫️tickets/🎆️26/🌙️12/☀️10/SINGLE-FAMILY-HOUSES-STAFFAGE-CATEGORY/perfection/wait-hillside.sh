#!/bin/bash
# ⏳️ Waits up to 9.5 minutes until the hillside workflow has N results: wait-hillside.sh <n>
J=/Users/ueli/.claude/projects/-Users-ueli-Documents-semio/4e91904d-32a5-4023-9e28-f5e16f5fb152/subagents/workflows/wf_ecd4b5f3-03c/journal.jsonl
for _ in $(seq 1 38); do [ "$(grep -c '"type":"result"' $J)" -ge "$1" ] && break; sleep 15; done; grep '"type":"result"' $J | sed 's|.*"result":{||' | cut -c1-330; date +%H:%M
