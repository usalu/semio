#!/bin/sh
T="$(cd "$(dirname "$0")" && pwd)"; L="$T/🗑️generated/coord/promote-retry.log"; cd /Users/ueli/Documents/semio
i=0; while [ $i -lt 120 ]; do i=$((i+1)); out=$(SEMIO_REPO_SEAL=promote repo --help 2>&1); rc=$?; echo "$(date +%T) try=$i rc=$rc $(echo "$out" | grep -i -E 'promot|busy|drift|snapshot' | tail -3 | tr '\n' ' ')" >> "$L"; if [ $rc -eq 0 ] && ! echo "$out" | grep -qi "not promoted"; then echo "PROMOTED $(date +%T)" >> "$L"; exit 0; fi; sleep 60; done; echo "GAVE-UP $(date +%T)" >> "$L"; exit 1
