#!/bin/zsh
T=${0:A:h}; O=$T/🗑️generated/move-rename
MIN_DISK_GIB=20 SLOTS=2 $T/claude-resource-guard.sh $T/claude-move-rename-cargo.sh > $O/cargo.log 2>&1; echo "cargo exit $?" >> $O/status.log
