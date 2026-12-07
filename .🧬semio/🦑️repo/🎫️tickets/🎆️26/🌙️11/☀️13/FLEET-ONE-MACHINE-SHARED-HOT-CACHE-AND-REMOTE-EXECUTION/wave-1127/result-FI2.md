ready to land: FI2c, FI2d, FI2e (chain c -> d1 -> d2, restaged on live; FI2c has 22 files, over the 20 guideline, one sealed-core unit)

Measurements (stage overlay ~/.l/3f08/st-FI2-000eab, pinned bun 1.4.2):
- tsc: no errors from FI2 files. Land tests 77 pass / 0 fail. frozen-run 4/4 (25 s) including the Python oracle row test. Trampoline 12 pass, 1 fail (graph-pinned kernel row, red on live too). Door tests 14/14. Store/closure/startup/output/command failures reproduce on live baseline (run5, t5.log).
- zero-touch suite: not run to a verdict; its 2 failures list workspace-specifier findings in files FI2 does not touch (live-red).
- Precheck: FI2c/FI2d/FI2e OK. Others now conflicting with FI2: MR1a (gates@FI2e), SI1g (tests/execute@FI2d), LT2d (trampoline@FI2c): they must restage onto FI2.
- d2 overlaps AW1a (land/batch, land/flow, land/tests): AW1a is queued later at the end; rebase it on FI2e if it lands after.

Fixes made: trampoline start-report wait (fast non-zero exit no longer reads as no start report/exit 75), policy startReportMilliseconds; corrupted stored snapshot healed by next promotion; promote mode promotes door+all kernels; `live` mode removed; land promotion text placeholder; frozen-run test spawns detached and kills the whole group (taskkill /T on Windows) so a failed assertion cannot hang; error name asserted as FAILED* (bun reports BuildMessage).

Follow-ups (not closed): trampoline still live-loads a 533-module static closure (options: copy closure into store at promotion, Bun.build bundle, pure kernel-selection leaf); hostImplementationV1 live branches; Rust fast paths defaultMode; graph service lost-start retry; blocked-record retry (5 s hold) after a fix is unverified.

## 12/06 afternoon: knock-ons and FI2f

- Knock-ons rebased with `--tip` (tools: /Users/ueli/semio-wave-sp/1206/FI2/tip.py): SI1g (execute deleted by FI2d; its command.child profile phase now lives in sealed/execution; its command and closure-command tests re-merged and keep a profilePhaseV1 port), LT2d (trampoline merged, `noneSaid` kept with the catalogue-driven light list). MR1a and AW1a needed nothing. Proofs: LT2d trampoline 13/0; SI1g command tests (Cargo and run-capture 3/3 once the proof overlay had CH1a's snapshot origin files; kernel-select and unnamed rows equal the live baseline), closure command 3/3, door 15/15.
- FX7 (1204): its trampoline kernel-table test mapped the pinned rows through environment:{} and failed `graph-pinned`; fixed in place in its stage (row = kernelRowsV1.find(kind)).
- FI2f (queued last, after FI2e,LT2d,N7g,GS1b; precheck OK): kernel selection no longer imports the 700-module invocation closure. parseBuildInvocationV1 and buildInvocationRequestsHelpV1 live in `invocation/parse`, extractGraphPolicyV1 in `generations/policy` (explicit re-exports in their old modules). Static trampoline closure: 56 modules (independent walker; 43 on the fresh overlay), from 799. New law `sealed/tests/lean` (Python walker plus Bun bundler over static imports only, max 64, forbids invocation and graph load). Fresh-overlay proof (repo stage test, 58 changed files): lean 1/0, selection 5/0, trampoline 13/0.
- The bundler counts 178 inputs when dynamic imports are followed: the promoter closure is loaded lazily and only when a promotion runs; that remains live by design.
- FI2c trampoline "12/1" was the graph-pinned row of the kernel-table test: the live pinnedFixture fix of 08:35 (verified green on the fresh overlay).

Open follow-up: hostImplementationV1 live branch (`invocation/plan`): without SEMIO_SEALED_DOOR_DIGEST it hashes the live root, seal and service revision. Every sealed command carries the digest, so the branch only serves direct runs and tests (resident revision tests, slice-pool overlay tests call it with {}); sealing it means refusing without a digest and rewriting those tests. Not started.

## Emergency land fix (12/06)
Changed: 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧬️schema/🔣️.json (ComputedImportSites row), 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts (refusal names the path). Live files un-hardlinked by copy-over (about 53k, no content change). Promoted via SEMIO_REPO_SEAL=promote; repo land baseline --list passes the image step. Cause of the refusal persisting: the sealed snapshot predated the schema row and promotion was blocked by nlink>1 sources from a hardlinked overlay.
