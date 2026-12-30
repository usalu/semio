#!/bin/zsh
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
# ⚖️ Types of the given stages, changed files only (no importers), one after the other with a small booking; one line per stage. A run ended at the grant says "too large for this": no verdict.
cd ${0:A:h}; export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsmonitor GIT_CONFIG_VALUE_0=false
for s in $@; do
 o="🗑️generated/types7-own-$s.txt"; TYPES7_IMPORTERS=no TYPES7_MEMORY=${OWN_MEMORY:-900} TYPES7_HEAP=${OWN_HEAP:-650} nice -n 5 ./stage-types-7.sh $s > "$o" 2>&1; c=$?
 v=$(grep -aE "^VERDICT|THE CHECK ITSELF|ENDED|changes no TypeScript" "$o" | head -1 | cut -c1-200); echo "$s exit $c: ${v:-$(tail -1 "$o" | cut -c1-200)}"; grep -a "^NEW" "$o" | cut -c1-300 | head -8
done
