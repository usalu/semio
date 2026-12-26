#!/bin/sh
# 📈️ Samples the resident memory of the running final link of a crate (rustc … --crate-type cdylib) once a second and prints its
# peak and seconds; ends after the link ended, or after the given seconds. sh sample-link.sh <crate_name> <seconds> <out file>
peak=0; seen=0; n=0
while [ "$n" -lt "$2" ]; do
  kb="$(ps -axo rss=,command= | LC_ALL=C awk -v c="--crate-name $1 " '$2 ~ /\/rustc$/ && index($0,c) && index($0,"--crate-type cdylib") {if($1>m)m=$1} END{print m+0}')"
  if [ "$kb" -gt 0 ]; then seen=$((seen+1)); [ "$kb" -le "$peak" ] || peak="$kb"; printf 'peak %s MB resident, %s s\n' "$((peak/1024))" "$seen" >"$3"; elif [ "$seen" -gt 0 ]; then break; fi
  n=$((n+1)); sleep 1
done
echo "done: peak $((peak/1024)) MB resident (not footprint), $seen s" >>"$3"
