# CAD History and Lifecycle Resume

The handoff's close-accounting and history suites have not yet been verified on the current tree. The prior `retire-suites.run` remained queued at scheduler position 10; the `cad-test` history and command binaries had been pruned. The historical single presence-close test passed, but that does not establish that the full suites pass. Source searches found no temporary `CLOSEDIAG` or `TTTALLY` probes in the framework or CAD editor.

A fresh `cad_editor_history_convergence` run was started through `repo cargo --store=shared --configuration=prototype --parallelism=1` from the editor package. Its immutable source snapshot is `sha256:0bc65051f861`. The result is pending. The child transaction, typed-child depth and fixture changes recorded in `history.md` still need this and the commands-lanes suite, followed by browser verification of child edits.

## Old Trace Triage

The 01:26 full history suite failed 15 of 16 at the original caller retirement heap assertion; the remaining conflict test reported `funded final payload extent cannot extend or reallocate`. Recovered the exact old executable in `cad-test-b` and reran `context::child_history_edits_end_to_end` with the repository's 64 MiB test-thread stack and `--nocapture`: it still failed at the same assertion, now `(0,0)` versus `(64,0)`, with its embedded `[DEBUG] close_source clock` print. The old captured run reported `(0,0)` versus `(91,0)`. Diagnostic printing inside an observed retirement could account for the capture-sensitive allocation, but this is a hypothesis; the old executable contains probes and cannot establish current behavior. A conflict rerun with backtraces was stopped because the old binary emits a backtrace for every replay close, producing no useful fresh verdict.

The partial-page refusal is deliberately raised when a funded final payload extent is extended. Current store batch fold code distinguishes open transactions, rounds their inverse capacity to a whole page, and uses exact capacity only for closed publications. This is a plausible resolution for a growing transaction, not proof that the original conflict path exercises that branch. Retest the conflict scenario on current source before making a change.

The fresh `repo cargo` run entered the capacity queue and was admitted to the 1536 MiB orchestration grant after about 147 seconds; individual compiler work has not yet produced a test result.

## Recovered Commands Executable

The 02:19 commands-lanes executable was recovered and run from the editor Cargo package directory with `RUST_MIN_STACK=67108864`. Fourteen tests passed in 12.27 seconds when the example-load test was excluded: this includes the previously failing presence-close, production-grant factory proof, and translate-across-two-panes cases. The full invocation was stopped after the example-load case had not completed for over a minute; it has no verdict. These results belong to the 02:19 executable and do not verify later source edits.

The example-load case subsequently passed alone in 56.63 seconds from that same executable, yielding 15/15 across separate invocations. `history-native-targeted.sh` is prepared for the single old conflict-history failure using the ticket's existing native store; it has not been started while another heavy native build holds capacity.

The fresh canonical run was cancelled after over nine minutes: source admission completed, but the cargo build entry showed no compiler progress for 148 seconds while holding a 1536 MiB orchestration grant, and the memory warden had cancelled the browser. The owned process reported SIGINT and leases released. No current-source history test result was produced; the targeted native fallback must wait for the other heavy grant.

The later full history-convergence admission reached Cargo but was blocked exclusively on the native artifact-directory lock held by scene retry3. At the coordinator's direction its admission was cancelled to release the dormant 4 GiB reservation; the generated log contains the lock wait. Once the store is free, retry with `sh "$T/admit.sh" 4000 1 sh "$T/link-probe.sh" fixture-suite-history_convergence "$E" test -p semio-s-artifact-cad-cad-editor --test cad_editor_history_convergence -- --test-threads=1`, where `T` is this ticket root and `E` the CAD editor `📦️packages/🦀️rust` directory.

## Parent operation wire

The current native `installed_parent_operation_wire_uses_the_authored_binary_codec` failed to finish with a fixed 4096-byte fixture grant (`🗑️generated/link-cad-parent-wire-current.log`). The cursor first needs its full inline codec frontier under `codec_birth_copy_bytes`; later Pack steps expose dynamic copy, capacity and depth demands. The fixture now follows those quotes per write and uses `retirement_demands` for close, matching the original operation wire. This source change has not yet been compiled or run; the old failure does not establish a production wire defect.

## Model child history receiver

The current native child-history acceptance failed with `installed operation wire has no original receiving capability` (`🗑️generated/link-cad-history-context-current.log`). The translated selection targets a Model member. Its prepared catalog previously copied the default canonical wire's absent receiver into the semantic wire even though `SemioModelMutation` supplies an authored encoded binary installer. The prepared-member macro now has an explicit persisted-wire opt-in, used only by Model; the other caller, BRep, retains its former wire. The funded Model member catalog law now checks its actual installed receiver before paid retirement. These changes and the child-history acceptance still need compilation and execution.
