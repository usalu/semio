#!/bin/zsh
# 🚦️ One serial stream of proofs in chunks, because every queue request waits for many minutes on a busy host: stream.sh <megabytes> <people per request> <id>… runs `prove.sh` on that many people per request through `q.sh` (run name `prove-<first id>`), one request after the other, so other lanes get their turn in between.
mb="$1"; n="$2"; shift 2
while (( $# > 0 )); do
  chunk=("${@[1,$n]}"); shift $(( $# < n ? $# : n ))
  zsh "${0:A:h}/q.sh" "$mb" $(( 1500 * ${#chunk} )) "prove-${chunk[1]}" "${0:A:h}/prove.sh" "${chunk[@]}"
done
