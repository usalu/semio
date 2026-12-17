# Bounded Chooser Operation Task

The mounted-source chooser regression uses a language-neutral fixture with operation 42, generation 7, exact hexadecimal cancellation arguments, plugin instance 17 and a bounded PNG selection. It invokes applyRequestFileOpenEffect with a stubbed chooser and effect dispatcher whose deferred sink receives the native admission, while keeping the real operation-task inventory. It checks transfer finish, admitted task visibility, a mismatched terminal, scoped cancellation and matching terminal cleanup. The signed-ingress branch is excluded.

Red run 20261213T162815718Z-55771-olq7w0 (512 MB, ticket chooser-operation.vitest.ts): chooser dispatch and transfer finish passed; the assertion for the native operation task failed because none exists. The later cancellation and terminal assertions await the production fix.

The fixed implementation passed all three focused tests in 512 MB repo capacity run 20261213T163035535Z-61389-o2yw8t. The added cases cover a transfer cancellation after dispatch but before operation admission, and an already-settled operation from the completion ring before the task reveal timer.

## Actual normal React verification

Headed run `20261213T162830623Z-56063-pmtagb` on 6186 showed an empty Tasks list despite the retained 512 × 512 chooser import having dispatched; no layer had published when the test timed out. With the handoff change, headed run `20261213T162954760Z-58979-ms1i0d` found a native filename task, cancelled `operation:17`, then matched every exported pixel and the layer stack against the original. A subsequent 32 × 32 public import succeeded. Undo again restored the exact layer stack and PNG bytes. These runs used the existing local preview guest. Signed browser actors have a separate dispatch path and were not exercised.

## Signed chooser refusal and handle isolation

The signed chooser callback now stops at a returned rejected result and reports the existing localized import failure. The red production-source fixture sent all three chunks after the first rejection (`20261213T163438505Z-64536-3y73mv`). The corrected fixture verifies only one chunk, a single import-failed notice, and transfer cleanup. It drives the real chooser host function with an injected signed transport result. No signed Hub browser was run.

The shared terminal inventory uses exact runtime handle identity as well as instance and operation. Combined focused suites passed 7 of 7 in `20261213T163610885Z-65760-tuytb8` under 512 MB. Nine live source and fixture files were saved to the local recovery store and read back exactly in `20261213T163702968Z-67687-hm68d8` with SHA `803538bec5ce77c7948e759b60576bf17795a959c56807c4fc8e214762a90454`.

Headed run `20261213T163630081Z-66123-12f1ks` repeated exact native cancellation, subsequent import and Undo on the final handle-scoped React source. It exited 0 with matching exported pixels and layers before and after the cancelled operation.
