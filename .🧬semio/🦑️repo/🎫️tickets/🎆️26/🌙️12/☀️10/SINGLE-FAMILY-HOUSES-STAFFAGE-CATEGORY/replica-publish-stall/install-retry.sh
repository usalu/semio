#!/bin/sh
LOG=/private/tmp/claude-501/s/608184944292/scratchpad/install-retry.log
cd /Users/ueli/Documents/semio || exit 1
for n in 3 4 5; do
  echo "attempt $n $(date +%H:%M:%S)" >> $LOG
  timeout 3600 repo capacity run --memory=3072 --language=en -- repo run repo-mcp:install --language=en > $LOG.$n 2>&1; rc=$?
  echo "attempt $n exit $rc $(date +%H:%M:%S) $(grep -a -m1 'deny_unknown_fields\|^error\|SyntaxError' $LOG.$n | cut -c1-200)" >> $LOG
  [ $rc -eq 0 ] && { echo INSTALLED >> $LOG; exit 0; }
  sleep 300
done
echo GAVEUP >> $LOG
