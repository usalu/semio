# Focused Menu Generator Recovery

The `fresh-wasm-priority` sweep recorded `generate-puzzle-3d` exit 124 while waiting for a project-graph slice and `generate-jack` exit 1 with resident failure reference `e5c869bf`. At inspection, its exact watcher PID 8917 was live with birth `Thu Dec 3 13:02:32 2026` and was running `check-dag`. This evidence does not establish that the resident failure has been fixed or that a retry will pass.

If that exact predecessor is still live at arming, the focused recovery can be invoked from the repository root with a fresh label and currently relevant priority PIDs. The example uses the observed predecessor as the priority; recheck it and add any other priority owners before invocation.

```sh
repo tools exec --light python -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/watch-menu-owner-sweep.py' --recover-from fresh-wasm-priority --prior-pid 8917 --wait-pid 8917 --label menu-recovery-1
```

The mode binds the two exact failure receipts, failure logs and predecessor watch log, captures the live process birth, and waits for that birth and the named priority PIDs to retire plus a fresh, clear enforcing warden. It then requires the predecessor's terminal summary to match both generator receipts and to show `check-puzzle`, `check-jack` and `runtime-puzzle` skipped for their expected dependency reasons. Only those two generators, two checks and the puzzle runtime test run, in the original order and with the existing commands and per-phase receipts. Failed generators still suppress their dependent checks. The original invocation without `--recover-from` retains the full 20-phase sweep.

The wait is bounded by the existing eight-hour watcher deadline, which may expire before the full predecessor sweep finishes. The mode refuses to arm after the prior owner has already retired because it cannot establish that owner's birth from a PID alone. A missing, incomplete, altered or inconsistent predecessor summary also refuses recovery. An exclusive recovery claim blocks duplicate instances; exceptional interruption or timeout leaves it in generated output for investigation and manual resolution after confirming the recorded owner and its descendants have retired. The claim does not coordinate unrelated independently launched jobs. The existing per-step deadline and cancellation behavior are unchanged.

Verification without dispatch: a red run failed before the selector existed; the revised test passed six neutral selection vectors against a SQLite oracle, the original 20 mocked full-sweep phases and a complete mocked five-phase recovery. The actual prior failure receipts and log signatures were read successfully, and the predecessor birth was observed live. No real recovery, generator, check or runtime test was launched.

The coordinator independently reran the sweep harness and confirmed all 20 full-sweep cases, six SQLite recovery vectors, and five focused phases. The real deferred recovery now has wrapper PID 99333 and owner PID 99372. Its log records the exact birth of original sweep 8917 and the receipts and failure logs it will use. It waits for the original sweep and Stdio 94536, which remain live. No recovery generator has started.

## December 4 interrupted watcher recovery

Owner 99372 exited on a census subprocess failure before starting any phase. Its error trace and unstarted label were verified, and its exclusive claim was retained as interrupted evidence. The watcher now checks live priority processes before attempting the census and retries a census subprocess failure while keeping the admission gate closed. A new focused test reproduced the exception and passed with the fix, alongside the 20 full-sweep phases, six SQLite recovery vectors and five recovery phases.

Replacement wrapper 77813 started owner 77853. Its live log recorded the original sweep 8917 birth and all four evidence digests, then confirmed it was waiting on 8917 and Stdio 94536. No recovery generator had started at verification.

## DAG build terminal and Store facade repair

The original sweep check-dag phase terminated with Cargo exit 101. Rust E0425 occurs expanding artifact_persisted_tagged_binary_operation in semio-s-artifact-stdio-deflate-mutations because its macro resolves $crate::os_store::tagged_pack_source. The receiving module already defines that helper and the publication module re-exports it. The OS Store component uses an explicit public list and omitted the helper. Added it to that list through the existing prepared operation wire export. The source assertion failed before the edit and all six assertions across macro use, facade route and receiving definition passed afterward. The original sweep has moved to check-flow. A fresh Cargo compilation of check-dag is outstanding.

The watcher now accepts a DAG-only check using the same Cargo ingress and outcome writer as the sweep. It verifies the DAG manifest and the repaired Store facade from the reported source snapshot. The mocked test went red before the mode existed, then passed with the full 20-phase and focused five-phase cases. Real wrapper 30165 and owner 30170 are confirmed live and waiting on the already-running menu, native Stdio, managed Hub and browser, and private component owners. The DAG Cargo process has not been dispatched.

## Procedural 2D issued caller recovery

The original menu sweep recorded `check-procedural2d` exit 1. Its log reported the same nested-caller authority refusal, reference `71ee6961`, as the paid CAD archive-read proof. This happened before Cargo could produce a result.

The focused retry uses the original Cargo commands for the package check and context-menu tests. Each receipt verifies the checked manifest and the live issued-caller repair against the command's held snapshot. The watcher test passed against the SQLite phase sequence alongside the full 20-phase sweep, the five generator recovery phases, and the DAG check. The real retry is queued as owner 32402 behind the existing sweep and CAD proofs. No procedural 2D Cargo result has been produced for this retry.

## Flow memory interruption recovery

The original Flow check exited 137. Its command log identifies the warden's compressed-memory danger decision and SIGKILL of the build child. The focused owner proof runs the original package check and context-menu tests in order. The SQLite-backed watcher test passed for both phases and asserted the held manifest in each receipt. The real retry is queued as owner 46078 behind the existing sweep and procedural 2D retry. No Flow test has run in this retry.
