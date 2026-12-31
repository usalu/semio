#!/bin/zsh
# 🧹️ clean-again.sh: a second pass of copies-cleaner.py for what was moved aside after the first had made its list.
T=${0:A:h}; C=$T/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS; while pgrep -f 'copies-cleaner.py 3' >/dev/null; do sleep 3; done
export CLEAN_PAST_QUIET=1 CLEAN_LOAD=70; exec /usr/bin/nice -n 10 $C/no-write-to-live.sh /usr/bin/python3 -I $C/copies-cleaner.py 2
