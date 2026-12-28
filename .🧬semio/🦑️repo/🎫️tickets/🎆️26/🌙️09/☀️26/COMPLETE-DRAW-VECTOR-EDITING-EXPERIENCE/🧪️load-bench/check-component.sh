#!/bin/zsh
# usage: check-component.sh <products>/browser/prototype [baseline products]  — one bench process at a time.
# Table on stdout and in 🗑️generated/check-<stamp>.tsv. RUNS (default 5) for the drawings that never opened.
cd "${0:A:h}"
S=/private/tmp/claude-501/s/246139639898/scratchpad; U=$S/fixtures-unreadable
new=$1 base=${2:-/Users/ueli/semio-draw-backup-2026-12-23/products-27dbb94da19c/browser/prototype} RUNS=${RUNS:-5}
[[ -f "$new/modules/🖍️draw/🌉️bridge.js" ]] || { print "no draw component under $new"; exit 1; }
[[ -f 🗑️generated/host.mjs ]] || node build.mjs >/dev/null
out=🗑️generated/check-$(date +%H%M%S).tsv
row(){ # set products cap file
  local log=$(PRODUCTS=$2 CAP=$3 EDIT=$5 LIMIT_S=${LIMIT_S:-120} TRACE=off timeout 150 node --experimental-wasm-jspi bench.mjs $4 2>&1)
  local result=$(print -r -- $log | grep -oE '^RESULT [A-Za-z]+ after [0-9.]+s|BENCH LIMIT reached' | head -1)
  [[ $result == *Error* ]] && result="$result $(print -r -- $log | grep -oE '"code":"[^"]+"' | head -1)"
  print -r -- "$1	${2:t2}	cap-$3	${4:h:t}/${4:t}	${result:-no result}	$(print -r -- $log | grep -oE 'longest-call=[0-9.]+s' | head -1)	$(print -r -- $log | grep -E '^ROUNDTRIP' | cut -c1-200)" | tee -a $out
}
never=($U/dump-a212-rl/005-checkpoints.5.bytes.bin $U/store/005-checkpoints.5.bytes.bin $U/store-gap6/006-checkpoints.6.bytes.bin $S/trial6071/gen/lim-63-nudge/02-nudge.bin $S/trial6071/gen/lim-64-nudge/01-ungroup.bin)
large=($U/large/layers1000.bin $S/trial6071/gen/lim-*/*.bin(N) $U/op-limit/lim-*/*.bin(N))
healthy=($U/dump-a212-rl/004-checkpoints.4.bytes.bin $U/store/004-checkpoints.4.bytes.bin $U/large/long2000-*.bin $U/large/B-6-*.bin $U/large/tr10-*.bin ../🧫️reload-hang/drawing-108-saves.archive $U/bad-versions/*.bin)
for f in $never; do for cap in off on; do for i in $(seq 1 $RUNS); do row never $new $cap $f; done; done; done
for f in $large; do row large $new off $f; row large $new on $f; done
for f in $healthy; do row healthy $new off $f; row healthy $base off $f; done
for f in $never $healthy $large; do row edit-save-open $new on $f 1; done
print "
SUMMARY (set cap file: ready/total, mean seconds, longest call)"
awk -F'\t' '{k=$1"\t"$2"\t"$3"\t"$4; n[k]++; if($5 ~ /ready/){r[k]++; split($5,a," "); t=a[4]; sub("s","",t); s[k]+=t}; c=$6; sub("longest-call=","",c); sub("s","",c); if(c+0>m[k])m[k]=c+0; if($7!="")x[k]=$7} END{for(k in n) printf "%s\t%d/%d\t%.1f\t%.2f\t%s\n",k,r[k],n[k],r[k]?s[k]/r[k]:0,m[k],x[k]}' $out | sort
