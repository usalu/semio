# Duplicate JSON keys in the R12 bundle

The six esbuild warnings named five JSON sources. Python’s `object_pairs_hook` strict parser in `strict-json-keys.py` rejected all five before the changes (`20261228T101916004Z-30865-2tnim1`) and accepts them afterward (`20261228T102125246Z-35566-eyvsql`). It checks every nested object, independently of JavaScript’s last-key-wins parser.

- Checkout lock settlement: removed the first shadowed `scopeRefused`; the live caller uses the later message with the same `{reason}` contract.
- Dev XLSX fallback: removed the duplicate and kept the earlier, more precise full-settlement text, which the existing independent SQLite fixture expects. The previous last-key-wins output failed that existing test; 5/5 pass after correction (`20261228T102125261Z-35567-sols1z`).
- Native host commitment: removed the first shadowed `Holders` object and retained the active 120-second wait, 1-second poll and notice used by `🚧️refusal.ts` and `♻️retire/💀️birth.ts`. Current holder tests pass 3/3 (`20261228T102137159Z-36047-pm4owf`); core commitment tests pass 7/7 (`20261228T102057581Z-34527-ezi7ow`). A separate older `🌱️birth/🧪️tests/holder-wait.test.ts` imports a nonexistent `describeHostCommitmentHoldersV1` and asserts an older holder shape; the formerly shadowed JSON cannot supply that missing export. That unrelated stale test was not modified or run.
- Remote operation: removed one identical `fault.required-argument` in each language; refusal-details test passed (`20261228T102057582Z-34530-pbhjs4`).
- Fleet collector: retained `reason.held` for live processes and renamed unit-cache custody to `reason.unit-cache-held`. `casStoreOutcomeV1` converts only the CAS protection-class `held` to that fleet reason, leaving underlying CAS classifications and other collectors intact. The neutral fixture and SQLite oracle check code and both translations; content-store tests pass 4/4 (`20261228T102057590Z-34528-fh2geo`). No fleet collection was run.

All changes are live source and tests only; neither B nor P was modified and the active graph was not controlled. No full bundle or native build was run.
