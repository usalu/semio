# Native preview integration audit

Current live-tree audit; the queued managed run 2495 had prepared its Cargo lane before the testkit fix, but whether it had captured source contents is not established. Treat any result as belonging to its actual observed source and rerun if necessary.

The host library mounts `🧬️component-preview/🦀️.rs` as `component_preview`; it mounts `📐️normal-patches/🦀️.rs` as `normal_patches`. The exact managed tests are:

```text
repo test-rust semio_os_infinite_world_host::component_preview::normal_patches::tests::fixed_pages_preserve_ownership_under_denied_birth_and_retirement semio_os_infinite_world_host::component_preview::normal_patches::tests::maximum_mesh_directories_fit_a_four_kibibyte_turn semio_os_infinite_world_host::component_preview::normal_patches::tests::sparse_sample_survives_denied_turns_and_retires
```

No managed test was started during this audit. `repo test-file` with `dry_run` did not return promptly and was cancelled. The named test route is derived from the actual crate manifest and module tree, not a completed route execution.

The owner now passes the genuine effect to preparation, sampling and retirement; records performed work; posts successful progress; and preserves the original funding error. `close_transport` propagates upload close failures. Direct searches across the framework found the changed selection and dynamic-retirement call sites; the frame transaction routes the original failure to `CloseFailure`, the shell converts it through `WorldSurfaceCloseFailure`, the mailbox forwards it, and the OS host distinguishes original and world failures. The generic retirement paths use `?`, explicit matching or test assertions. This is a source audit, not a typecheck or proof of GPU behavior.

The production ownerless chrome turn previously reached `SampleUpload::close_step`, whose original close requires a source parent. Chrome's worker now advances its unrelated maintenance without touching retired worlds. Before dispatching that worker, the existing caller-backed frame-deferred step advances one retired world with its own `StepContext` on both native and WASM paths. On error it restores the cursor and interaction, releases the already reserved interaction future, and returns the original error. The caller-backed retirement narrows its existing terrain cap to the caller's remaining retained grant and posts terrain progress once; pending terrain returns before the preview owner, whose own effects post their separate progress.

The older ownerless `advance_world3d_retirement_step()` method and its private sequence state were removed. Its two test consumers now use the standard original fixture caller and the caller-backed method. A framework-wide Rust source search found no remaining references to the removed entry or sequence. Syntax-only parsing passed for the method's source, its state declaration and initialization, and both migrated tests; no Rust typecheck or integration test was run.

The language-neutral `retired-world-maintenance.json` fixture is used by the shell integration test for an ownerless turn, zero Work, zero retained grant, exact one-item terrain admission and eventual caller-funded completion. The test also checks that unrelated chrome maintenance advances. The ticket's SQLite oracle and routing/accounting source checks passed; syntax-only parsing passed for the changed shell view, frame-action caller, shell retirement and integration test. The Rust test and typecheck have not run, and the fixture's shell owner does not itself construct an active preview upload. Preview page and receipt behavior is covered separately by the funded normal-patches and component funding tests, also awaiting the managed run.

## Focused exact-source control-flow harness

`chrome-retirement-source-harness.ts` extracts the current production `advance_world3d_retirement_step_in`, its terminal helper and the world/chrome pending gates in memory, then compiles those exact bodies against explicitly stubbed dependencies using the ticket's standalone Rust route. All four tests passed: zero Work and zero grant retain the owner and prior fault without posting progress; a terrain turn intersects the caller grant with the existing cap and posts exactly one receipt; a semantic fault retains its owner, suppresses automatic world work while allowing unrelated chrome, survives a denied retry and clears on a funded retry; and an original error remains distinct from an overrun debit while both preserve the owner. The harness also checks the actual view and dispatch source for the pending gate and its placement before the shared native/WASM branch. It removes its generated binary afterward.

This verifies the extracted methods' control flow under the stubs; it does not typecheck the actual dependencies, exercise a real preview receipt, or establish native renderer integration. The queued managed run remains necessary.

One definite live-tree testkit mismatch was fixed: `🎛️host/🧰️testkit/🦀️.rs:26` now unwraps the fallible component retirement result before using it as a boolean. Syntax-only parsing with `nightly-2026-07-20 rustc --edition=2021 -Zparse-crate-root-only -Zunpretty=ast-tree` passed for the testkit, normal-patches and selection-owner source files. This did not invoke Cargo or typecheck those files.


## Normal deferred terrain fault

An independent source audit found that caller-funded ordinary frame maintenance ignored the stored WorldDynamicFault: shell surfaces returned Ok(true) and retained the faulted owner, while the frame dispatcher only checked OriginalTurnFailure. Shutdown already logs the exact typed fault and reports the frame fault. The ordinary dispatcher now does the same, preserving the original failure separately and preserving the retired owner. A faulted retired front is excluded from automatic chrome requeueing; other chrome work remains pending independently. A later explicit funded retirement attempt clears and re-evaluates the fault, while a zero-fuel or zero-item turn leaves it unchanged.

The language-neutral retirement fixture and shell integration source now cover retained fault ownership, blocked automatic retry, denied retry and funded retry. The SQLite fixture and source-routing oracle passed in run 20261227T093624455Z-4129-a0wedr; rustc parse-only for the four changed Rust sources passed in 20261227T093558438Z-2317-8906c4. These checks do not compile or run the Rust shell integration test, do not exercise a real terrain fault, and do not establish full type correctness. No compiler job or scheduler change was started.
