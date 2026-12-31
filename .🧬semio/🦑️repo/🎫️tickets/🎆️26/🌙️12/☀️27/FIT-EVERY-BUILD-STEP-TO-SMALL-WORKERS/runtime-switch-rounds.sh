# 🎚️ Repeats the import phase on live's text with the runtime's memory switches in rounds, each round in another order, so neither a warm disk cache nor the load favours one of them. `real` is what live gives every process that reads the graph (`graphChildEnvironmentV1`: heap as for 512 MB, freed pages back at once); `none` is the bare runtime. Every run waits for the calm of the hub (`hub-calm.py`); runs that already have their row are not repeated. One row per run: name, seconds, CPU, digest, peak footprint and largest resident memory in MB, load. usage, from the checkout root: runtime-switch-rounds.sh <output file>
D=$(cd "$(dirname "$0")" && pwd); B=$(ls ~/Library/Caches/semio/runtimes/bun/90987a3a*/bun); G="$D/../FAST-LANDINGS-AND-TESTS/hub-calm.py"; OUT=$1; touch "$OUT"
one() {
 name=$1; heap=536870912; purge=0; small=
 case $name in none) heap=; purge=;; realsmol) small=--smol;; real1024) heap=1073741824;; esac
 python3 -I "$G" wait || exit 1
 load=$(sysctl -n vm.loadavg | cut -d' ' -f2)
 python3 -I "$G" run env OTHER_SETTING=1 BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 ${heap:+BUN_JSC_forceRAMSize=$heap} ${purge:+MIMALLOC_PURGE_DELAY=$purge} /usr/bin/time -l "$B" $small "$D/import-phase.ts" live 2>&1 | awk -v n="$name" -v l="$load" '/^whole [0-9]/{s=$2;c=$5;d=$NF} /maximum resident/{r=$1/1048576} /peak memory/{p=$1/1048576} END{printf "%-8s %7s s %6s cpu %s peak %5.0f resident %5.0f load %s\n",n,s,c,d,p,r,l}' >> "$OUT"
}
for order in "real realsmol none real1024" "none real1024 real realsmol" "realsmol real real1024 none"; do for name in $order; do at=$((at+1)); [ "$(grep -c " cpu " "$OUT")" -ge "$at" ] || one "$name"; done; done
echo done >> "$OUT"; cat "$OUT"
