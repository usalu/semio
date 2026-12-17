# Browser e2e readiness (2026-12-15)

## Run once port 6022 listens
```
cd "$REPO/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
export SEMIO_CACHE_PLACEMENT=checkout
curl -sf http://127.0.0.1:6022/ >/dev/null && curl -sf http://127.0.0.1:6022/🔌️plugin-modules/🏭️process/🧾️receipt.json | head -c 200
export HUB_RECEIPT=$REPO/.cache/b/p/m/browser/prototype/modules/🏭️process/🧾️receipt.json   # optional: served receipt must equal local
touch 🗑️generated/d14-republished        # chrome-serial-d14.sh waits for this marker
./chrome-serial-d14.sh machines-all panels docs place steps   # first batch; no args = all 42 serially; summary in 🗑️generated/d14-summary.txt
# Firefox BiDi after Chrome (system Firefox 161, no driver needed):
SCENARIO=process-actions-<name>.json TAG=ff-<name> bun verify-process-firefox-bidi.ts   # bun = .cache/b/t/m/bun/*/bun
```
Detach from tool timeouts; kill only own pids (no pkill -f).

## Binaries (static check)
- `repo tools verify`: 21 of 22 ok (bun 1.4.2, node, python, chromium-1248 playwright). Only `bazel` is missing and is not needed here.
- System Google Chrome 159 (`chromium.launch({channel:"chrome"})`) and Firefox 161 are present. No geckodriver is used (native BiDi).
- The shell `repo tools list` fails: the 2026-12-11 `repo` binary cannot read the freshly rewritten tool registry. The MCP `tools_verify` works.

## Static findings (scenarios vs product)
- Fixed: `gen-actions-machines.py` crashed on localized `{en,de}` catalog labels. It now normalizes them. Machine inspection input is `Label (EN)`, no longer `Label`. Regenerated `process-actions-machines{,-all,-metal,-concrete,-robotic,-import,-update}.json` (1130 steps; `check-scenario-syntax.mjs` 0 problems). Backups are in the scratchpad.
- OK: receipt path `/🔌️plugin-modules/🏭️process/🧾️receipt.json` (local receipt exists), "needs/have" reason text, catalogue row `Machine — Capability`, "Place capability", Workshop sections per catalog label, `Import Model…` row vs `Load Model…` command.
- STALE and unresolved (need a decision on the product):
  - `gen-actions-constraints.py` and `gen-actions-de.py` runpy the old `gen-actions-machines.py` (`m["load"]`, `m["en"]`), i.e. the Dec 6 version. That version survives in `.cache/f/lost/1797001578488-000000-g1-m15/.../gen-actions-machines.py`. It assumes `Kerf (mm)` labels, `✕`/`⚠` prefixes, Rules/Tool/Duration lines and `scenario-catalog.py` planning.
  - The current editor panels (catalogue, workshop and inspection, rewritten 15:50 today) do not render those lines; only their unit tests (Dec 14) still expect them. Until this is reconciled, expect failures in constraints, de, remove-workshop-machine, range, range-import (`Kerf (mm)`, Rules, Tool, Duration, Placement blocked).
  - The machine groups use fixed `OVER` stock sizes, not per-capability planning. Capabilities added since then (about 114) may be unplaceable or show a weak volume change.
  - `gen-actions-history-capability.py` asserts the demo step layout and fails.
  - Step Inspection shows raw `machineId`/`capabilityId`, not localized names (`PL7` in place expects localized).
