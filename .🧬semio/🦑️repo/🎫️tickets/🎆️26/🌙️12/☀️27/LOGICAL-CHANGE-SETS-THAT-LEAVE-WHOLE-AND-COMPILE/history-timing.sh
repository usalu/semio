#!/bin/sh
# usage: history-timing.sh <repository> <paths file>; times the installed sync program's question to git (whole history, names only) with two delta caches in alternating order, then the question of the text on live (only the named files). Prints time, processor time, peak memory, load. Reads only; options only for the call; 100 s at most each.
PATHS=$2; cd "$1" || exit 1; export GIT_OPTIONAL_LOCKS=0 LC_ALL=C; O=$(mktemp -d)
one() { name=$1; shift; l=$(sysctl -n vm.loadavg); nice /usr/bin/time -l timeout 100 git --no-optional-locks -c core.fsmonitor=false -c core.quotepath=false "$@" > "$O/out" 2> "$O/err"; c=$?
  python3 - "$name" "$c" "$l" "$O" <<'P'
import os,re,sys
n,c,l,o=sys.argv[1:];t=open(o+"/err").read();r=re.search(r"([\d.]+) real\s+([\d.]+) user\s+([\d.]+) sys",t);m=re.search(r"(\d+)\s+maximum resident",t)
print(f"{n}: {r[1] if r else '?'} s, processor {float(r[2])+float(r[3]):.1f} s, peak {int(m[1])/1e6:.0f} MB, exit {c}, answer {os.path.getsize(o+'/out')/1e6:.1f} MB, load{l}" if r and m else f"{n}: no numbers, exit {c}: {t[-200:]}",flush=True)
P
}
W="log --format= --name-only --no-renames --no-color -z HEAD"
one "whole, as installed 1" $W
one "whole, cache 1 GB 1" -c core.deltaBaseCacheLimit=1g $W
one "whole, as installed 2" $W
one "whole, cache 1 GB 2" -c core.deltaBaseCacheLimit=1g $W
one "whole, cache 512 MB" -c core.deltaBaseCacheLimit=512m $W
set --; while IFS= read -r p; do set -- "$@" ":(literal)$p"; done < "$PATHS"
one "only the named files ($#), as on live 1" $W -- "$@"
one "only the named files ($#), as on live 2" $W -- "$@"
sysctl -n vm.swapusage; rm -r "$O"
