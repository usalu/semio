not ready: precheck prints `RR4 ['chain-conflict:component-pass@J1b']` (inherited; J1b, J2c and MM2c print the same, RR4's own files are clean). It printed `RR4 OK` at 02:44 and changed when A2e was restaged at 02:50. Stage `/Users/ueli/semio-wave-sp/1204/RR4/stage` (18 files) is complete and proven, queued as `RR4 ... RR3b,MM2c`; it lands as soon as J1b is restaged.

# RR4 - verified resumable component pass restore (12/05)

## What it does
- A completed component pass is stored as ONE stage-cache entry under RR3a's `StageKeyV1` (source closure, lock, toolchain, profile, upstream digests + MM2a invocation identity): the staged wasm files, `record.json` and the published compile observation `receipt.json` (the thing RR3 lacked).
- On the next run `consultPass` restores it: entry digests and exact roster (RR3a), record schema, exact package set, receipt status 0 and receipt-to-component digest binding. Any failure is a typed miss (`inputs-changed` with `previousKey`, `outputs-mismatch`, `unreadable`) and leaves no directory.
- `CargoProvenanceSessionV1.adopt` hands the stored observation to the same session/seal/close/publish path as a fresh one: it re-observes the restored component, requires equality with the stored artifact digest, rebinds only `stagedPath`, and streams the receipt through the same sink. A mutation after adopt is rejected by the seal ("before transfer"), as for a fresh pass.
- Driver wiring: `component-pass/🟦️.ts` (consult before Cargo, `restoredOutcome` feeds the unchanged streaming/provenance code, `storePasses` after the seal). Restore is off, with a logged bilingual line, when `retainCompilationBytes` is set (retained bytes need live compiler outputs). Identification failure logs `unidentified ... built and not stored` (en/de), never silent.
- Cargo identity moved to `🗃️stage-cache/🪪️cargo-identity` (framework) so the driver and RR3b's library share one definition; the library re-exports it explicitly.

## Proof (overlay, nice 15, one process at a time, pinned python 3.14.5)
- adopt: 3 pass. Fresh vs adopted receipt equal modulo `stagedPath`; Ajv schema admits it; TS leaves and RFC 6962 root equal an independent Python model (`🐍️leaves.py`, stdlib only); refusals for a differing staged digest / wrong component set; mutation after adopt publishes nothing.
- restore: 7 pass. Pass key equals the independent Python model on 12 scenarios; round trip + Python verification of the on-disk entry; source edit -> `inputs-changed` + supersession; 7 accepted-but-invalid entries -> typed `unreadable`; tampered file -> `outputs-mismatch`; store refusals; en/de messages.
- driver (stub Cargo, real rustc dep-info, one reservation, two runs): 1 pass. Cargo compile calls 1 (the second run compiled nothing); log shows `missed`, `stored`, `restored` once each; staged bytes equal; receipts equal modulo `stagedPath` (12073 bytes each); `context.provenance()` of both runs equal; Python leaves/root/sources equal and equal the provenance root.
- Before/after: Cargo calls for two identical runs 2 -> 1; wall of the second run 15.9 s -> 8.1 s (stub; fixed run overhead dominates, not a real compile).
- Regression: RR3b library `♻️stage`, wasm `♻️stage`, support-stage, `🗃️stage-cache`, fonts `♻️stage` pass (7 files, 34 s).
- tsc over the 14 stage `.ts` files: 0 errors in them (23 unrelated errors in other lanes' live drift files).

## Fonts admission (real, not fake)
- New test `🔤️fonts/♻️stage/🧪️tests/🔌️real-admission`: real private repository, real products store (`withRepositoryCacheStoreV1(..,"products",..)`), real `admitCargoSelectionV1`, real cargo planning/lock refresh on a cut. Result: the products store IS accepted (storage reservation + recheck pass, closure admitted, digests equal the files' own sha256).
- Defect found and fixed: RR3b's prepared port read `<cut root>/Cargo.lock`; the packer belongs to the `🧰️framework` workspace whose lock is `🧰️framework/Cargo.lock`, so identification threw ENOENT and the font build silently went back to "not identifiable, builds as before" on every run. Now `preparedFontStagePortV1` (exported from `📸️prepared`) takes lock and toolchain from the workspace the admission reports (`AdmittedCargoSelectionV1.cargoWorkspace`); `FontStagePortV1.identity(cargoWorkspace)`; unit test asserts it. The font stage test fake gained the same contract.

## Disclosures
- Incident: at about 02:00 an unchained write after a failed `cd` overwrote the live `/Users/ueli/Documents/semio/🟦️.ts` (7658 bytes of my test text over the 3398-byte tracked file) for about 2 minutes; restored from an overlay clone, sha 387ef06df597 equals HEAD, `git status` clean for it. No other live file written.
- Predecessor defects seen while proving (NOT in my stage, proof-only workarounds in the overlay, now deleted): (1) J1b's `🧵️job-slots` tree drops `componentJobSlotWaitLineV1` that MM2c's driver imports (H445A0i has it) - I appended a shim in the overlay; (2) N4b's unit-cache lane/launch/launcher trees are stale against live (`claimLaneCollectionV1` vs `reserveLaneContinuationV1`) - overlay kept live for N4b; (3) every stub driver test of this chain (e.g. 10 of 13 in `🔏️seal`) fails with `Registered actual Cargo profile workspace owner required` because `passHistoryProfileV1` needs a registered owner; my driver test builds its stub workspace at a registered runtime owner path. (4) receipt `binary dep-info discovery` test fails in the overlay (rust executable lookup; code under test unchanged by me, my `🟦️.ts` change there is purely additive, +60 lines).

## Known limits
- Consult is local only (no fleet claim); reclamation is local slot supersession only.
- A fresh generation kind never benefits (its cache is per generation).
- The restored receipt keeps the original build's args, `buildDirectory` and `builtAtMs`; only `stagedPath` is rebound.

## Stage files (18)
native-build: `🟦️.ts` (adopt), `🧩️component-pass/🟦️.ts`, `♻️restore/{🟦️.ts,🧬️schema/🔣️.json,🧪️tests/{🟦️.ts,🔣️.json,🐍️model.py}}`, `🧪️tests/♻️restore/🟦️.ts`, `🧪️tests/🎭️stub/🟦️.ts` (+`repeat`), `🧾️receipt/🧪️tests/♻️adopt/{🟦️.ts,🐍️leaves.py}`, `🗃️stage-cache/🪪️cargo-identity/🟦️.ts` (+ packages mirror); library `♻️stage/🟦️.ts`; fonts `♻️stage/{🟦️.ts,🧪️tests/🟦️.ts,🧪️tests/🔌️real-admission/🟦️.ts}`, `📸️prepared/🟦️.ts`.
