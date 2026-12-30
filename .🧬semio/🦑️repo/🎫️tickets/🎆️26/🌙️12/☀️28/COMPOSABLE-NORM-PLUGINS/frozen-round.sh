# frozen-round.sh: runs every test of the six norm plugins of ~/norm-frozen, one plugin and one test program at a time; removes the test programs of a plugin afterwards
N="$(cd "$(dirname "$0")" && pwd)"; B="$N/../../../🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/booked.sh"
for x in ${PLUGINS_ALL:-energy product-data eurocode-ground eurocode eurocode-structural eurocode-materials}; do for k in ${KINDS:---lib surface_render compliance_gate}; do case $k in --lib) ;; *) k="--test $k";; esac
  L="$N/🗑️generated/frozen-$x-$(echo "$k" | tr -dc a-z_).txt"
  for try in 1 2 3; do PLUGINS=$x JOBS=2 sh "$B" 3300 2 sh "$N/frozen-test.sh" test $k --no-fail-fast -- --test-threads=1 > "$L" 2>&1; grep -q '^test result' "$L" && break; LC_ALL=C grep -qE '^error\[E' "$L" && break; sleep 20; done
  echo "$(date +%T) $x $k: $(grep '^test result' "$L" | cut -c1-90) $(grep -aE '^test .*FAILED' "$L" | tr '\n' ' ') $(LC_ALL=C grep -m1 -aE '^error' "$L" | cut -c1-150) free $(df -m / | awk 'END{print $4}')"
done; find "$HOME/norm-proof/b/build/debug/build/semio-hub-norm-$x" -type f -perm +111 -size +20M -delete 2>/dev/null; done; echo ROUND DONE
