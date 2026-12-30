#!/bin/sh
T=$(cd "$(dirname "$0")" && pwd)
cd "$T/../../../../../../.."
python3 -I "$T/keep-merge.py" verify
P=""
if [ "$#" -eq 0 ]; then
  set -- repo-cas-status repo-limits-command repo-remote-execution-status repo-limits-inventory capacity-ledger capacity-sampling capacity-run-admission repo-fleet-status repo-cache-custody repo-doctor process-lease-status repo-scheduler-tests repo-capacity-command repo-claim-command filesystem-file-claims
fi
for c in "$@"; do P="$P -p semio-framework-$c"; done
sh "$T/native-cli.sh" ${SEMIO_TEST_VERB:-test --offline --no-fail-fast} -j 2 $P > "$T/🗑️generated/native-test.log" 2>&1
echo "exit $?"
grep -n "memory guard" "$T/🗑️generated/native-test.log"
python3 -I "$T/show-errors.py" "$T/🗑️generated/native-test.log" 700 | head -120
grep -E "^test result|^\s+Running|^test .*FAILED|panicked at" "$T/🗑️generated/native-test.log" | cut -c1-250
