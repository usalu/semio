#!/bin/sh
for i in 1 2 3 4; do out=$("$@" 2>&1 | grep -v "^\[pid\|^<launch"); if ! echo "$out" | grep -q "closed\|triggerUncaught"; then echo "$out"; exit 0; fi; sleep 8; done; echo "$out" | head -5
