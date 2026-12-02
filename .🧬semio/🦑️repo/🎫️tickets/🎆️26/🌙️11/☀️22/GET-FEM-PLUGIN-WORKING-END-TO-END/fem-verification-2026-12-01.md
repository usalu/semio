# FEM end-to-end verification, 2026-12-01

The verified component is deployed on all four local routes. See the [final published verification](#final-published-verification).

## Baseline browser component

The local 2D and 3D editors and their standalone viewers served a 229,311,159-byte WebAssembly component with SHA-256 `064dd227961b36a567039659b3b0c876fca3e774e7f80e9160d83d7987ccfd31`. The workspace's component artifact was linked on November 30 at 17:36. These results establish behavior on that build.

| Surface | Headless Chromium | Behavior exercised |
|---|---:|---|
| 2D editor | 15 passed | Opens the Demo, shows 12 nodes and converged static results, exposes both windows and workbench controls, and opens node inspection. |
| 3D editor | 16 passed | Opens the Demo, shows 16 nodes and the `Case: dead` results scene, exposes both windows and workbench controls, and opens node inspection. |
| 2D viewer | 9 passed | Viewer role, read-only controls, model and mesh, zoom, camera drag and caption. |
| 3D viewer | 10 passed | Viewer role, read-only controls, model and mesh, zoom, camera pan and orbit, and caption. |

These 50 rows recorded zero fatal browser console entries. The editor runs covered boot, shell and node selection. The viewer runs covered their full matrix.

## Browser matrix corrections

- The old caption check accepted diverged 2D results and stale retained frames as settled. It also missed valid modal and buckling captions in both editors. The JSON fixtures expose seven failures on the old check and all twelve pass with the correction. The solution checks keep the static startup criterion, accept resolved eigenmodes when waiting for a solve, and retain the updating marker when reading a caption.
- A filter matching no checks previously returned success and printed `0 checks`. It now returns 2, and a valid `shell.` filter lists 13 checks for 2D. An actual failed matrix row now returns 1 unless a boot hang sets exit code 3.
- Result-display checks now wait for a settled frame. The Mode Index check requires the Mode 2 frequency caption in both editors.

The 2D browser reached modal mode 1 at 0.460 Hz, buckling mode 1 at factor 9.165, and modal mode 2 at 6.764 Hz. Editing the node's X from 4 to 6.5 started a new analysis that converged in 24 iterations. The 3D browser reached modal mode 1 at 3.817 Hz, buckling mode 1 at factor 251.862, and modal mode 2 at 4.077 Hz. Editing the node's X from 10 to 6.5 returned to a settled `Case: dead` result.

## Reproducible 3D display regression

Starting on the Demo, select Modal, select Buckling, then select Modal again. The first two selections settle with the values above. Returning to Modal leaves its mode-1 view at `Preparing result view` for at least 150 seconds, even though the Mode combobox reads Modal. An earlier run that continued to change Mode Index reached mode 2 in the same session. The tightened browser runner reports the mode-1 failure and returns exit code 1.

A separate fresh Demo run selected Modal and then Mode Index 2 successfully. The archive round trip, rejection of a JSON file as an archive, and all example-selection checks, including Concrete Forest and House, also passed in the deployed 3D editor.

A filtered browser trace reproduced the mode-return failure on the private preview. The guest received all three display commands at sequences 3680, 4263 and 4926. The first modal and buckling jobs finished. Returning to Modal emitted no new job, and subsequent guest polls reached idle. See the [request-owner and wakeup review](fem3d-mode-return-review-2026-12-01.md).

The candidate fix re-arms 3D mounted effects once when cleanup releases a key that a live consumer still requests. It uses the owner's existing selector and gives unrelated retirement steps no wakeup. The focused native law exercises the owner transition with a validated modal receipt, a switch to buckling and a request for the retiring modal key. The source passed Rust parsing. Native execution and the fresh browser run remain pending.

## Reproducible 2D selection regression

On the published build, edit element `e5` Start from `p0_l1` to `n1` and End from `p0_l2` to `n2`, then select material `steel` in the tree. The edits both land, but in three fresh repetitions the inspector stayed on `e5` for at least 16 seconds after the material click. The instrumented repetition showed the tree row received focus and remained unselected. Selecting the same row without the edits updates the row selection and inspector within three seconds. See the [host retirement review](host-retirement-review-2026-12-01.md) for the diagnostic evidence and the [strengthened native law](📓️2d-selection-after-edits.md) for the browser-equivalent sequence.

A sequencing control waited for a new converged result after each edit. Both edits then settled and steel selected successfully. This isolates the selection failure to the overlapping workflow.

The private preview reproduced the failure with the same Wasm bytes and freshly generated browser bridge and shard worker. A single-edit control selected steel as soon as the solve converged. With both edits overlapping, the result caption stayed superseded and the row remained unselected for all 20 three-second observations.

The guest trace staged the second endpoint edit at sequence 13112. The active analysis job reported failure at 13284, and the guest received its `fem2d.session-cancelled` completion at 23609. The steel `interactionSelect` command reached the guest at 52391 as command 158. Five polls reported `CommandPending`; sequence 52413 returned `CommandComplete` with no effects, patches, presence or fault. The guest continued to return `more-work` and emitted neither a replacement solve nor a reserved selection job through the captured trace.

The candidate exchange fix keeps the deferred effects pump armed while completing the already-dispatched command with its normal reply frames. Previously, a deferred effects pull could return an empty exchange that was then marked applied. The fix addresses that reply boundary, and the fresh browser run must still establish recovery of the superseded solver.

## Source and build verification

The repository MCP resolved the reused ticket from the Codex installation directory. The repository CLI found the ticket in the workspace and confirmed it was already open under Running FEM. Repository build commands stalled in source snapshot capture, so the browser runs used the available local Node and Chromium, and a native offline Cargo build was started in the existing short-path WebAssembly lane.

When C: approached 25 GiB free, the running Wasm build had started 332 compilation units without a compiler error. The automatic approval review blocked removal of the identified old `C:\z\p` Cargo profile with a policy rejection. The repository collector offered only a 16 KiB retired entry. The existing Wasm build and target lanes were copied to J: without removing the originals, and the same locked profile was restarted there.

- FEM JavaScript package: 13 Vitest files passed, two skipped. There were 62 passing tests and two skips. The separate combination-stress oracle exited successfully.
- The standalone 2D and 3D TypeScript artifact packages both bundled and imported using the repository's bundle mode and declaration compiler. Each public bundle exposed 19 exports. The declaration closure contained 73 files for 2D and 81 for 3D.
- Existing framework effect-view suite: two Bun tests and seven assertions passed. The new Rust exchange-reply law still needs execution.
- Both TypeScript window configuration contracts pass with the existing Ajv and fast-json-patch oracles. Their strict document validators now recognize the authored `x-semio-display-only` annotation. Strict TypeScript compilation passed and the 3D window contract Vitest selection passed four tests. See the [composition verification](📓️composition-verification.md).
- Repository MCP startup previously withheld the entire build tool surface because the doctor tool bound an unsupported flag. It now binds the catalogue's `--fix` flag. The local MCP server advertised 63 build tools, including `doctor_repair`, and the independent Vitest/Ajv surface suite passed all six checks.
- The isolated preview materializes a specified component into the ticket's generated directory and overlays it on the existing local server. The published module is untouched. The baseline preview served its staged core with HTTP 200 and rendered converged 2D results. Optional guest export recording omits host clock imports to retain enough of the interaction for diagnosis.
- Native builds exposed a missing mesh dependency in the FEM 2D session catalog. The manifest now declares the workspace dependency and the four affected lockfiles record it. Locked package metadata checks passed for those workspaces. A later compile also found that the tracked original-typing module and its test inputs were missing despite unchanged callers. Those files were restored byte-for-byte before restarting verification.
- The canonical package runner advanced past source capture, then stopped because the local graph cache uses an obsolete record format. The direct bundle and declaration checks above completed independently of that cache.
- Both exact TypeScript SQLite snapshot suites passed 45 tests and 791 assertions. The 2D test now checks the authored IDs from its fixture and supplies empty and duplicate IDs explicitly to exercise the rejection paths. A repeat with a 120-second per-test timeout allowed the existing IEEE round-trip check to finish while Cargo was compiling. See [SQLite snapshot tests](📓️sqlite-snapshot-tests.md).

## 2D admission follow-up

The previous cancellation records its own source version, which cannot suppress admission of a newer source version. A separate ownership review ruled out the full retirement-table scenario. The 64-slot table and shell pool have equal capacity, and current-to-retiring transfers preserve exclusive shell ownership. A current job must own one of those shells. Exhaustion of the shell pool itself can cause repeated preflight work, but the trace does not show pool occupancy. No capacity retry was added. See [2D selection after consecutive edits](📓️2d-selection-after-edits.md) and [2D capacity invariant review](📓️2d-capacity-invariant.md).

## Native 3D mode-return regression

The focused `fem3d_return_to_retiring_modal_rearms_pending_effects_once` law passed on native Rust (one passed, 30 filtered). It drives the retained-owner release and consumes the one-shot notification. The fresh browser run remains the check for the linked component, host cleanup pump, and rendered mode result.

## Published 2D examples and archive

Six additional 2D functional checks passed on the published component. They cover archive download and round-trip import, refusal of a JSON file without changing entity counts, reload of Demo, clearing through No example and restoring Demo, and the example choices. The restored Demo has 12 nodes and nine elements. This run establishes a baseline for those workflows while the current-source component compiles.

## 2D region-command build dependency

The native compile reached five unresolved mesh references in the 2D editor commands for adding and patching regions. The editor-command manifest now declares the existing mesh dependency, and the 2D, 3D and hub lockfiles carry the matching record. An audit of FEM plugin references found the other direct declarations already present. The 3D editor commands do not call the mesh crate.

## Native 3D artifact and engine suites

All 10 artifact library tests and all 25 engine library tests passed. The artifact suite includes the independent Bun SQLite edit, public owner projection, and cancellation-prefix checks. The focused mode-return law passed separately.

## Native exchange reply regression

The generic runtime exchange law passed (one passed, one filtered). It checks that an already-dispatched command completes with its normal reply frames while its pending-effects continuation remains armed. The focused 2D editor law compiled and entered execution after the command dependency was restored. The previous Wasm invocation reproduced the missing dependency using its older resolution, and a locked invocation with the revised manifests is running in the same J: lane.

## Native 2D artifact and engine suites

All eight artifact library tests and all 25 engine library tests passed. Coverage includes the previous cancellation case, an independent Bun SQLite edit, and the scikit-fem/SciPy continuum oracle. The dedicated host simulation for two element edits remains in execution.

## FEM SQLite receipts and projections

All seven native SQLite receipt and projection tests passed. They cover forecasts charged for the original decode and encode work, and denied field admission. The separate TypeScript SQLite snapshot suites passed as recorded above.

## Fresh browser component

The locked native browser build exited zero after compiling the corrected 2D command package and the hub component. It produced 229,337,597 bytes with SHA-256 `c8abf71c0a317988a29abd8c902e7b21f59a418a16c8d25628134405ce2895f3`. The output is distinct from the published baseline. The preview stages this artifact before running the browser regressions.

The isolated preview materialized 34 files from that same SHA-256. Both fresh viewer matrices exited zero with nine 2D and ten 3D passing checks. The first fresh 2D browser regression also exited zero. Both endpoint edits landed, the steel row became selected on the first observation, and the inspector showed material steel while the caption still reported the superseded analysis. An added final assertion in the same probe now waits for current convergence during a second run.

The fresh 3D browser run confirmed Modal mode 1 at 3.817 Hz and Buckling mode 1 at factor 251.862. Returning to Modal mode 1 remained at `Preparing result view` for the full 150-second limit, and the runner exited with a failure. The passing native request-owner law does not cover the browser reactor's obligation to keep advancing live cleanup after it would otherwise report idle. The follow-up inspects that scheduling boundary and repeats the browser run with a guest trace.

Both complete shell-and-tree selections also passed on the fresh build, with 28 2D and 29 3D checks. Together with the 19 fresh viewer checks this covers 76 passing browser checks outside the focused regressions. The 12 language-neutral caption tests passed again.

The strengthened 2D browser case selected steel and rendered its inspector, but failed the added convergence assertion after 150 seconds. The untruncated fresh trace staged the Start edit at sequence 4663, started its analysis job at 4946, staged the End edit at 5826, then recorded no further FEM job start through sequence 62758. From sequence 10000 it recorded 5626 turns spending 4096 copy bytes and 65 items, and 5195 spending 768 copy bytes and 13 items. These match the admission census's per-step byte cost, and the proposed instrumentation will distinguish whether the completed witness is lost or the render owner changes. See [2D solve admission trace](📓️2d-solve-admission-trace.md).

In 3D, waiting 35 seconds after selecting Buckling did not restore Modal index 1. Index 2 then settled in 2.6 seconds at 4.077 Hz, and index 1 stayed pending on return. A private control that supplied extra funded turns only after the second Modal command instead settled mode 1 in 3.635 seconds. The untruncated trace confirmed 89 original MoreWork and 4122 original Idle responses after that command, and a new modal job at sequence 9255. The ordinary failing interval offered 95 polls and started no replacement job. The diagnostic bridge is private to the ticket. Production work now targets scoped runnable retirement after a request has become deferred.

The native consecutive-edit simulation remained CPU-active and exited with a Windows fast-fail status before emitting an assertion. A direct launch without Cargo's configured stack independently exposed an immediate default-stack overflow. The next direct launch uses the existing 64 MiB Cargo setting and captures uncensored output. The browser replacement failure is independently established above.

## Scheduling candidate and diagnostic build

The 3D candidate checks for a live consumer whose latest selector names a closing request owner. It samples that interest after pending-effects processing, then reports more work only for an interested instance whose recent maintenance can run. `Blocked` and `AwaitingInput` park the instance until an external input. Existing retirement steps keep their original grants. The existing selector law and a new park/reactivate law are queued on the warm native lane.

The 2D Demo census takes 76 steps, consistent with the repeating 64-step and 12-step charges in the trace. The next Wasm build includes opt-in, sampled logging for census completion, shell reservation, pending admission and reconciliation. The instrumentation is temporary and will be removed after the exact branch is confirmed. Both ordinary browser probes will run on the rebuilt component, with no synthetic extra host turns.

## Confirmed 3D scheduling fix and 2D credit overflow

The next diagnostic build linked successfully as 229,348,228 bytes with SHA-256 `eea547c29d6cfd9ed76aa52ad40922c3af85610162d998fa2c39e6e7e92e5f14`. Its ordinary 3D browser run used no forced host turns and passed Modal at 3.817 Hz, Buckling at 251.862, then Modal again at 3.817 Hz. The final switch settled in 551 ms. The revised 3D exact-selector law also passed natively.

The 2D admission instrumentation identified the actual failure at generation 3. The census completed in a 12-item final slice, with a matching render revision and 62 free shells. The third per-shell forecast was 1,773,571,017 bytes while two retained forecasts had charged 3,547,142,784 bytes in aggregate. The total would be 5,320,713,801 bytes. It overflowed the Wasm32 `usize` sum inside the ledger, so reservation failed before a pending shell could be published and the census restarted. These numbers account for work forecasts and do not indicate that the app allocated that amount of live memory. The fix widens aggregate charges while preserving each job's admissible size, and replaces the target-dependent fixture that explicitly expected the third reservation to fail under Wasm32.

## Clean component and focused laws

The locked clean build produced 229,339,679 bytes with SHA-256 `5e0c0fa2c6374a000b42df0c6c1805d945a984a616bd354c0e951706456f6fa7` and exited zero. A binary search confirmed the temporary 2D admission logging marker was absent. The preview emitted the same digest and 34 files.

Both native credit-ledger laws passed. The 2D fixture accumulates 6,031,540,224 bytes, above the 32-bit limit, while maintaining per-shell and duplicate checks and releasing all credits. The independent Bun/SQLite fixture oracle passed one test and two assertions. The 3D counterpart preserves the existing reservation bound across every shell and releases the complete ledger. The reactor's deferred-retirement state law also passed. Its root-workspace test compilation exposed missing test-only imports in the shared aggregate-admission fixture, which now imports those names explicitly.

## Clean browser regression results

Both focused editor probes and both complete viewer matrices exited zero on the clean component SHA-256 `5e0c0fa2c6374a000b42df0c6c1805d945a984a616bd354c0e951706456f6fa7`.

- The 2D editor changed e5 Start to n1 and End to n2 in consecutive edits, then selected steel and displayed the material inspector. The replacement solve reached `Converged · 28 / 512 · Residual 3.244e-9` about 4.3 seconds after the selection observation.
- The 3D editor selected Modal, Buckling, and Modal again with ordinary host scheduling. The first and last Modal views showed 3.817 Hz. Buckling showed factor 251.862. The final Modal result appeared in 533 ms after the runner began waiting for its caption.
- All nine 2D and ten 3D viewer checks passed, covering boot, rendering, camera controls, read-only behavior, and captions.

## Local publication verification

The native publication emitted the verified SHA-256 `5e0c0fa2c6374a000b42df0c6c1805d945a984a616bd354c0e951706456f6fa7` and 34 generated files. All 39 files in the staged artifact manifest were byte-identical to their installed counterparts. The editor and viewer routes on ports 6086 through 6089 all returned HTTP 200 with that receipt.

The direct published-route matrix recorded 76 passes and zero failures: 28 in the 2D editor, 29 in the 3D editor, nine in the 2D viewer, and ten in the 3D viewer. This verifies the active local publication in addition to the focused clean preview regressions above.

The backtrace-enabled native overlap simulation later localized its failure to delivery of a framework-reserved completion. The native job driver returned an app fault wrapping `receiving decoder absent`. This was a separate run of the earlier binary on native 64-bit Windows. The clean browser overlap case, the two portable credit laws, and the 3D reactor state law passed independently.

Both exact regression cases also passed on the direct published editor routes. The 2D edits and steel inspection ended with the same 28-iteration result and residual of `3.244e-9`. The 3D result returned from Buckling to Modal mode 1 at 3.817 Hz. These replays used the normal servers with the isolated previews shut down.

## Published documents and native fixture

The published 2D and 3D editors exported archives, rejected invalid JSON without changing entity counts, reimported their archives, and accepted a subsequent node edit. The archive checks now require the restored solve to settle. The 2D restore reported convergence in 13.2 seconds. Both reruns recorded zero fatal errors. The earlier 2D runner classified the exact `native.begin_close ... unsupported backtrace` diagnostic as fatal despite successful import and editing. A focused harness regression confirmed that the corrected classification still counts genuine unsupported errors and page exceptions. All 13 browser-runner unit checks passed. The published examples also passed, including clearing and restoring Demo and the 3D House and Concrete Forest switches.

A focused native law reproduced the test driver's absent receiving decoder before the fix. The test driver now supplies a caller-issued, receipted decoder to the original job turns and closes it through that caller. The focused law passed with the repair. This is native test infrastructure. The published component and runtime behavior are covered independently by the browser checks.

## Native bridge

The current native FEM bridge built offline with its lockfile. Its public `list-mutations` command returned valid v2 JSON with 39 unique IDs for each dimension, including region verbs in 2D and solid verbs in 3D. A 2D results-target query exposed the transient playback-clock mutation. The bridge command router exposes mutation inventory. The snapshot transformations were exercised separately by the native artifact, TypeScript SQLite, and published editor archive checks. See [native bridge verification](📓️native-bridge-verification.md).

## 2D mode-return parity

The same published Modal → Buckling → Modal check was extended to 2D. In that run Modal mode 1 rendered at 0.460 Hz and Buckling at 9.165, then returning to Modal mode 1 remained at `Pending` for the full 150-second limit. This case uses display-mode commands without document edits. It exercises the 2D closing-request lifecycle through the same shared scheduler hooks that were already wired for 3D. A return-only funded-turn control and the 2D application wiring are in progress.

The old 2D return-only control staged Modal, Buckling, and Modal at sequences 11535, 13170, and 14811. Its untruncated trace showed 66 original MoreWork and 4122 original Idle responses after the return, with no new job start. The private control supplies turns but cannot deliver the one-shot notification that the old 2D application omitted. The 2D implementation now supplies both the exact closing-selector interest and the matching owner-release notification through the existing framework hooks. Its native law also checks unrelated app isolation and clearing the flag on close. See [2D mode-return review](fem2d-mode-return-wakeup-2026-12-01.md).

## 2D replacement effect batching

The first 2D wakeup candidate built as `3993ad53d0bd8df74d03c53e034b561673e00134e6c8779b66dcfcdf98c02ee1`. Its native exact-key release law passed. The browser consecutive-edit solve and 3D mode return passed again. 2D mode return remained pending, including when the private host supplied extra funded turns.

The instrumented build `42098c389e4c0d5e6f3202d9d187bd89f8921ec6afb45083d2d164ffe1f31ec9` showed that the old Modal shell's snapshot return completed, the matching key was released, and the scoped retry was consumed. The same Modal key then staged on a fresh owner. The uninstrumented traces each emitted one late cancellation for the already-completed Buckling job `17496484552334376964`. It occurred at sequence 23454 in the ordinary run and 23461 in the forced-turn run. Neither trace contained a subsequent job start or completion callback. The 2D reconcile path returned those detached cancellations before looking at the pending replacement. The follow-up preserves that cancellation and continues the funded reconcile so it can also emit its ready replacement solve.

The focused native effect-batching law passed. It covers the detached terminal Buckling cancellation, the same-call Modal spawn, cancellation-only behavior, and preservation of notices. The clean browser replay exercises the actual snapshot, job, and rendering paths.

## Clean mode batching build

The clean component linked as 229,350,030 bytes with SHA-256 `b7a4f67043e7d5915c8cafce3583c4f47dea0b2e382f6a652ea47725a7f32253`. A binary search confirmed both temporary diagnostics were absent. All three ordinary preview checks exited zero.

- 2D Modal → Buckling → Modal produced 0.460 Hz, 9.165, and 0.460 Hz. The final caption appeared in 15.4 seconds after the test began waiting for it.
- 3D Modal → Buckling → Modal produced 3.817 Hz, factor 251.862, and 3.817 Hz. The final caption appeared in 514 ms.
- The 2D overlap replay selected steel after both endpoint edits and converged in 28 iterations with residual `3.244e-9`.

## Final published verification

All four local routes returned HTTP 200 for SHA-256 `b7a4f67043e7d5915c8cafce3583c4f47dea0b2e382f6a652ea47725a7f32253`. All 39 files in the staged artifact manifest matched their installed counterparts byte for byte.

| Published surface | Passing browser checks |
| --- | ---: |
| 2D editor | 35 |
| 3D editor | 38 |
| 2D viewer | 9 |
| 3D viewer | 10 |

The 92 distinct checks cover both editors' shell, tree, mode return, archive workflows, and examples, plus both full viewer matrices. This count uses the later, stricter example replays for their matching check IDs. There are zero failures in those final observations.

The earlier example harness could accept a changed combobox label while reading the old artifact roster. Its redundant repeat selection of an already-loaded Demo also preceded the next example request. The final harness verifies the current model when it already matches the example, waits for a changed nonempty roster when replacing it, then checks settled results. Separate No example → Demo cases still exercise actual Demo replacement. Concrete Forest loaded 20 nodes and 20 elements. House loaded 63 nodes, eight solids, three materials, and 63 supports. The canonical Demo, Forest and House identities were checked against their authored example data.

The full latest native 2D editor-session library suite passed 31 tests with zero failures. It includes the portable credit ledger, exact closing-key wakeup, and detached cancellation plus ready spawn cases. The native registry driver's existing narrow-grant custody and bounded failure-reply laws also passed after the fixture repair.

The full native 3D editor-session library suite passed 32 tests with zero failures, including the House solver.

A replay directly against the installed 2D editor edited both endpoints of e5, selected steel, and converged in 28 iterations with residual 3.244e-9. Its diagnostic capture also showed that older, unconditional wasm-only selection traces filled Chromium's error console during successful dispatch and completion. The five trace writes were removed while preserving cancellation and completion behavior.

The strict replay exited 1 on the previous build with 244 trace messages while the endpoints, inspector, and solve all passed. A valid clean replay must also observe zero unconditional selection traces.

### Published rebuild without selection traces

The current 176,334,072-byte component has SHA-256 `ab5449a29bb1148e044108270549516367b2ba755b08ae8d8bb5c5c4482d569c`. The guest binary contains none of the three diagnostic markers checked. All 92 browser checks in the table passed again on this component, with each surface completing in one run. The separate overlap replay selected steel after both e5 endpoint edits and converged in 28 iterations at residual 3.244e-9, with zero unconditional selection traces. The four installed routes returned HTTP 200 and their receipts identify the new digest. All 39 installed files matched the verified preview manifest.

A separate replay on the installed 2D route then repeated both endpoint edits, selected steel, converged at residual 3.244e-9, and counted zero unconditional selection traces.

### Native overlap fixture

The native harness now lends a decoder to reserved jobs, delivers their terminal output, and consumes each reserved commit outcome with the same effects, events, UI scope, and history fields as the runtime. Bounded settlement preserves receipts across host turns so active solver jobs continue to receive work while an edit is publishing. The exact test waits for the authored selection and endpoint values and establishes that the mounted FEM analysis is still live before submitting the second edit.

The focused native overlap regression passed in 938.01 seconds. It published both e5 changes, witnessed the replacement analysis in flight before the second edit, then verified the exact steel selection, a converged current result, and the material inspector. The earlier attempts exposed two independent fixture gaps, a missing reserved-job decoder and an unread reserved commit outcome.

### Ticket closure

The ticket was closed through the repository MCP. After the write protection window expired, its scoped artifact purge removed 88 paths totaling 4,996,571,657 bytes. The automatic approval review rejected the direct recursive deletion with the reason “blocked by policy.” The repository purge retains small output, so 143,263,748 bytes remain under the ticket’s generated directory. The verification report was preserved and the four local routes still served the verified component after the purge.
