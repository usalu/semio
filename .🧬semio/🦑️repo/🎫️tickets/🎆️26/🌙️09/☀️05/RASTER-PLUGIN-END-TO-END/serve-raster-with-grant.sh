#!/usr/bin/env bash
cd "$(dirname "$0")/../../../../../../.." || exit 2
export PATH="$HOME/Library/Application Support/semio/fleet/entry/native:$PATH" SEMIO_LANGUAGE=en SEMIO_OFFLOAD=finals SEMIO_VITE_HMR=0
out="$1"
for attempt in $(seq 1 8); do
  log="$out-$attempt.txt"
  repo capacity run --memory=2048 --cpu=2 -- repo ./📜️script.ts dev playground raster react prototype --source-cut > "$log" 2>&1; rc=$?
  echo "attempt $attempt rc=$rc"
  grep -qE '^error(\[E|: couldn)' "$log" && exit 1
  case $rc in 75|137|143) sleep 60 ;; *) grep -qE 'admission-tempfail|root-entries-changed-during-capture|warden] the build cannot finish' "$log" && sleep 60 || exit $rc ;; esac
done
exit 75
