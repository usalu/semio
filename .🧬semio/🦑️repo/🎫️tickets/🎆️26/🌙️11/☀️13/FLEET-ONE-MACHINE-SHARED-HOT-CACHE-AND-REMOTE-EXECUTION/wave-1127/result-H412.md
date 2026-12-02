ready to land: /Users/ueli/semio-wave-sp/1201/H412/typefix (typecheck by the train's gate; land FIRST)

Fixes (live-red typecheck errors that refused r285):
- warden/🧪️tests/🟦️.ts line 981 (error reported at 984,74): the `ceilings` literal passed to runHostWardenLoopV1 lacked `finalLinks` (CompileBudgetPolicyV1 gained it); added `finalLinks:[]`.
- offload/🧪️tests/🧷️memo-root/🟦️.ts lines 30-31: `expect<unknown>(…)` as in H392/H373.
- cargo/🚪️launcher/🟦️.ts (223,275): NOT reproducible by reading live: `cargoRequestIdentityV1` returns {buildKey,requestKey} and `cargoTimingLedgerRowV1` (⏱️timing) now takes exactly that as `request`; types agree, so the signature was fixed after the 11/30 17:10 report. Nothing staged for it.

Proof: only read. A single `repo typecheck --all-errors --no-importers` of the three files sat 20+ min in the fleet queue (load ~45) and returned nothing; the stage is unproven by a run.
Order: stage touches 2 files; H404/r307 (warden test, other lines) and H404/H373 (memo-root, same typing fix) overlap: land H412 first, they rebase three-way cleanly (identical hunk in H373).
Evidence for H406: `cd 🧰️framework && repo typecheck --no-importers --all-errors <warden test> <cargo launcher> <memo-root test>` (foreground, default fleet worker routing) started 01:39:38 (12/01), produced no output for 25 min 30 s (killed 02:05 by H412, pid 34166), 1-min load 40-48 throughout.
