#!/bin/zsh
# 🧪️ Verify probe outcomes, report identities, and publication changes gate the chain.
set -eu
T="${0:A:h}"
D="$T/🗑️generated/wu-chain-test-$$"
mkdir -p "$D"
trap 'rm -rf "$D"' EXIT
cp "$T/run-wu-chain.sh" "$D/run-wu-chain.sh"
cat > "$D/fake-bun" <<'STUB'
#!/bin/zsh
count=$(cat verify-count 2>/dev/null || echo 0)
(( count++ ))
echo "$count" > verify-count
[[ "$count" == "$FAIL_VERIFY_AT" ]] && exit 1
[[ "$count" == "$INVALID_VERIFY_AT" ]] && { echo invalid; exit 0; }
if [[ "$2" == process ]]; then hash=${(l:64::a:)}; provenance=${(l:64::b:)}; else hash=${(l:64::c:)}; provenance=${(l:64::d:)}; fi
[[ "$count" == "$CHANGE_VERIFY_AT" ]] && hash=${(l:64::e:)}
echo "$hash $provenance"
STUB
cat > "$D/report.py" <<'STUB'
import json, os, sys
report = {"run": {"passed": True, "ranSteps": 1, "expectedSteps": 1,
    "hubReceipt": {"wasmSha256": "a" * 64, "provenanceSha256": "b" * 64},
    "roboticReceipt": {"wasmSha256": "c" * 64, "provenanceSha256": "d" * 64}}}
if os.environ["BAD_REPORT"] == "1" or (os.environ["BAD_WORLD_REPORT"] == "1" and sys.argv[1].endswith("-world-report.json")):
    report["run"]["roboticReceipt"]["provenanceSha256"] = "e" * 64
if os.environ["MISSING_REPORT"] != "1":
    with open(sys.argv[1], "w", encoding="utf-8") as output: json.dump(report, output)
STUB
cat > "$D/run-wu.sh" <<'STUB'
#!/bin/zsh
[[ "$V" == *"-$FAIL_PROBE" ]] && exit 1
[[ "$V" == *"-$MISSING_PROBE" ]] && exit 0
echo 0 > "🗑️generated/$V-wu.status"
python3 report.py "🗑️generated/$V-wu-report.json"
[[ "$V" == *"-$BAD_EXIT_PROBE" ]] && exit 1
exit 0
STUB
cat > "$D/run-actions.sh" <<'STUB'
#!/bin/zsh
[[ "$FAIL_WORLD" == 1 ]] && exit 1
[[ "$MISSING_WORLD" == 1 ]] && exit 0
echo 0 > "🗑️generated/$V-world.status"
python3 report.py "🗑️generated/$V-world-report.json"
[[ "$BAD_EXIT_WORLD" == 1 ]] && exit 1
exit 0
STUB
chmod +x "$D"/*.sh "$D/fake-bun"
for scenario in pass failed-probe missing-probe bad-exit-probe failed-world missing-world bad-exit-world bad-report bad-world-report missing-report stale-output changed-publication changed-after-world failed-verification failed-initial invalid-identity; do
  export FAIL_PROBE=none MISSING_PROBE=none BAD_EXIT_PROBE=none FAIL_WORLD=0 MISSING_WORLD=0 BAD_EXIT_WORLD=0 BAD_REPORT=0 BAD_WORLD_REPORT=0 MISSING_REPORT=0 FAIL_VERIFY_AT=0 INVALID_VERIFY_AT=0 CHANGE_VERIFY_AT=0
  case "$scenario" in
    failed-probe) FAIL_PROBE=2;;
    missing-probe) MISSING_PROBE=2;;
    bad-exit-probe) BAD_EXIT_PROBE=2;;
    failed-world) FAIL_WORLD=1;;
    missing-world) MISSING_WORLD=1;;
    bad-exit-world) BAD_EXIT_WORLD=1;;
    bad-report) BAD_REPORT=1;;
    bad-world-report) BAD_WORLD_REPORT=1;;
    missing-report) MISSING_REPORT=1;;
    stale-output) MISSING_PROBE=2; mkdir -p "$D/🗑️generated"; echo 0 > "$D/🗑️generated/$scenario-2-wu.status";;
    changed-publication) CHANGE_VERIFY_AT=5;;
    changed-after-world) CHANGE_VERIFY_AT=17;;
    failed-verification) FAIL_VERIFY_AT=3;;
    failed-initial) FAIL_VERIFY_AT=1;;
    invalid-identity) INVALID_VERIFY_AT=1;;
  esac
  rm -f "$D/verify-count"
  rc=0
  V="$scenario" WU_BUN="$D/fake-bun" "$D/run-wu-chain.sh" || rc=$?
  if [[ "$scenario" == pass ]]; then [[ "$rc" == 0 ]]; else [[ "$rc" == 1 ]]; fi
done
print '16 chain cases passed'
