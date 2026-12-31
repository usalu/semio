#!/bin/zsh
# 🧺️ types-joint-7.sh <number>: the light type check of a joint stage laid by joint-stage.py, one place in the line for all its stages; importers they share are judged once. Clean (exit 0, three zeros) clears every stage in it as long as they land in the named order. Log: 🗑️generated/types7-joint-types-<number>-CHECK-ONLY-stage.log
[ -n "$ZSH_VERSION" ] || exec /bin/zsh "$0" "$@"
[ -s ${0:A:h}/first-joint-types-$1.txt ] && export TYPES7_FIRST=${0:A:h}/first-joint-types-$1.txt  # 🥇️ judged before the rest
exec /bin/zsh ${0:A:h}/types-row.sh joint-types-$1-CHECK-ONLY-stage
