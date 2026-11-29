# Warden Containment Drift: keepsProgress

- Failure: containment test saw an unexpected `keepsProgress: true` on granted subjects.
- Decision: intended contract. The schema (`🧬️schema/🔣️.json`) declares it, the TS source (`🟦️.ts`, granted-subject builder and the `kills` rule) and the Python oracle (`🧪️tests/🐍️.py`) both emit/honor it. Only the stored fixture expectation was stale.
- Fix: added `"keepsProgress": true` to the two stored `granted` expectations in `🧪️tests/🧫️fixtures/🔣️.json` (grant-booking case, suspended-tree case). No source or schema change.
- Result: containment test 8/8 pass, warden `🧪️tests/🟦️.ts` 70/70 pass.
