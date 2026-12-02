#!/bin/zsh
# 🧹️ Keeps the data volume above 20 GB free while the ticket's shared cargo build dir grows: every 15 min prunes cargo unit dirs untouched for 12 h, only while no cargo/rustc runs (a running build may read old units) (cargo rebuilds what is needed) and logs to 🗑️generated/disk-janitor.txt.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; B=$T/🗑️generated/native-tests/build/debug/build
while true; do
  free=$(df -g /System/Volumes/Data | awk 'NR==2{print $4}')
  if [ "$free" -lt ${JANITOR_MIN_GB:-20} ] && [ -d $B ] && ! pgrep -q -x rustc && ! pgrep -q -f "bin/cargo "; then
    /usr/bin/find $B -mindepth 2 -maxdepth 2 -type d -mmin +${JANITOR_AGE_MIN:-720} -exec rm -rf {} + 2>/dev/null
    echo "$(date +%T) free=${free}G -> $(df -g /System/Volumes/Data | awk 'NR==2{print $4}')G" >> $T/🗑️generated/disk-janitor.txt
  fi
  /bin/sleep 900
done
