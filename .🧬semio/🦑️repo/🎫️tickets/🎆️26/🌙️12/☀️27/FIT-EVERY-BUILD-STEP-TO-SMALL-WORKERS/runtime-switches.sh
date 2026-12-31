# 🎚️ Peak memory, time and CPU of the import phase on live's text with switches of the runtime alone, no code changed: as it is, small heap (`--smol`), a heap sized as for 2 GB of memory, and freed pages given back at once. usage, from the checkout root: runtime-switches.sh <output file>
D=$(cd "$(dirname "$0")" && pwd); B=$(ls ~/Library/Caches/semio/runtimes/bun/90987a3a*/bun); : > "$1"
one() { echo "== $1 $(date +%T) load $(sysctl -n vm.loadavg)" >> "$2"; shift 2; env BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 /usr/bin/time -l "$@" 2>&1 | grep -vE '^t=' | grep -E 'whole |command-sources|maximum resident|peak memory|rror' | cut -c1-170; }
one "as it is" "$1" "$B" "$D/import-phase.ts" live >> "$1"
one "--smol" "$1" "$B" --smol "$D/import-phase.ts" live >> "$1"
one "heap as for 2 GB" "$1" env BUN_JSC_forceRAMSize=2147483648 "$B" "$D/import-phase.ts" live >> "$1"
one "pages back at once" "$1" env MIMALLOC_PURGE_DELAY=0 "$B" "$D/import-phase.ts" live >> "$1"
one "--smol and pages back" "$1" env MIMALLOC_PURGE_DELAY=0 "$B" --smol "$D/import-phase.ts" live >> "$1"
echo done >> "$1"; cat "$1"
