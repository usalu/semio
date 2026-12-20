# Native retained test mount and verification

This review adds no active source mounts. The release coordinator must confirm the memory and health release has captured its source cut before the retained test mount enters that checkout.

## One callable change set

1. Mount `closed.rs` in the existing native checkout lease crate and reexport `ClosedCheckout`. Keep the shared generation lock, exact content and roster verification, bounded extent, and pre/post physical rechecks. The first selector can only serve file-only retained root Cargo workspaces accepted by that proof.
2. Mount `retained_test.rs` in the Cargo request crate and accept its exact isolated prototype form alongside the existing retained release form. Check the live retained test policy as part of the retained-only ingress. The existing release transaction remains separate. Mounting just the request branch is broken: the native Cargo handler currently treats every accepted retained form as a release form and expects a release manifest.
3. Mount both the native Cargo continuation and its branch in the Cargo handler. Branch on the exact retained test request before the release-manifest assumption. Retain the compiler partition with `session::with_compiler_custody`, create a standard `Launch` and compiler-owned `Scratch`, pin the normal offline Cargo home, refuse disabled capacity, and retain the real checkout proof through the continuation. The main CLI manifest already directly depends on the checkout lease, Cargo request, owned tool process, host capacity request and Serde crates.
4. Resolve the two registered Cargo child commands through `tools::prepare_owned_cargo`, as the retained release owner already does. Use `capacity_observation::tool_admission(...)` and the existing `run_scoped_with_cancellation` for both phases on the same live booking. The metadata child reads full locked/offline format-1 metadata under the bounded native admitted capture pattern. The lightweight manifest-only gate requires `--no-deps` and cannot prove the path dependency closure. Keep Cargo process status and cancellation from the owner, and validate the metadata response in `Source::admit_metadata` before compiling. Launch the exact test child using the same scope, configure Cargo arguments and job tokens through `CargoChild` and the existing capacity environment, and verify scratch outputs outside the retained tree. Keep the existing host guard. Do not invoke the generic hook path that can generate sources inside an unowned checkout. The post-child checkout recheck must precede publication, including a successful test result.
5. Mount `merged.rs` in the standalone test-rust command crate with its eight checked dependency edges and their lock entry. Add an explicit native retained selector to the existing test-rust ingress and expose it in the command usage in English and German. Keep the ordinary default route and the existing live `--no-merge` behavior. Treat the selector as a request to acquire the named managed checkout, never as proof. Bind the selected workspace from that checkout's Cargo metadata and use only qualified paths against the root workspace in this first slice. Refuse an unavailable requested generation rather than forwarding a retained request to the script default. Pass the held checkout to the merged scheduler wrapper and ensure Cargo children use the actual retained cwd, living origin and normal independent Cargo capacity.
6. Keep the change set separate from the release cut. Stage the complete connected change for an exact compile and a scoped landing. Do not publish a partial module mount, a manifest without its lock entry, or a parser that reaches the release-only branch. Use the existing repository overlay and landing operations only if the checkout coordinates fit the path rules. Re-read all touched shared files and lock entries before the actual cut.

## Findings to resolve before the first mount

- Resolver output for retained Cargo must come from the owned subprocess with strict output bounds. Reusing an unverified JSON document, ambient snapshot variables, stat-only fingerprints, or a local manifest discovery call is insufficient.
- The standalone front end can use the registered lightweight no-deps metadata only to select package/target/filter names inside the already held source. The stronger full metadata proof belongs to the actual compiler owner. Only Cargo-owned working and output directories can enter that continuation.
- Retained test-rust workers currently write localized follower lines. Resolve bilingual replay by binding the requested language to a cohort or by localizing neutral output at the receiver. Keep follower output scoping and a bounded cleanup path before normal deployment. The existing neutral output decoder and failure-capture path should determine which user-visible output belongs to the called paths.
- The first closed retained route is intentionally root-workspace only and bounded by the existing checkout extent budget. Normal large or link-bearing retained trees cannot be marked eligible with the current proof. The public live default needs the larger content-cohort owner and a parity proof before any switch.
- An explicit retained invocation must never accept an unowned scheduler-job marker as a capacity grant. Cargo must get a real owner-controlled booking. A nested call can only depend on an already authenticated live scheduler ancestor, and its own Cargo start still needs physical authority.

## Exact verification

These are the small targets to run once the connected mount exists. Run sequentially through the repository gate during the quiet window.

| Package | Exact filter |
| --- | --- |
| `semio-framework-checkout-snapshot-lease` | `closed::tests::closed_checkout_refuses_missing_extra_and_unverified_sources` |
| `semio-framework-repo-cargo-request` | `retained_test::tests::retained_cargo_test_form_is_closed` |
| `semio-framework-repo-cli-test-rust-command` | `merged::tests::batches_share_only_attributable_exact_filters` |
| `semio-framework-repo-cli-test-rust-command` | `merged::tests::exit_code_and_exact_harness_evidence_both_constrain_the_verdict` |
| `semio-framework-repo-cli-test-rust-command` | `merged::tests::cargo_child_clears_the_scheduler_job_claim` |
| `semio-framework-repo-cli-test-rust-command` | `merged::tests::scheduler_ids_cannot_address_logs_outside_the_job` |
| `semio-framework-repo-cli` | `repo_cli::cargo_request::retained_test::tests::metadata_must_name_all_local_inputs_and_the_exact_test_target` |
| `semio-framework-repo-scheduler-tests` | `ticket::physical::rust_replays_the_shared_merge_admission_and_late_verdicts` |
| `semio-framework-repo-scheduler-tests` | `ticket::physical::shared_failure_keeps_owner_code_while_cancelled_watcher_preserves_work` |
| `semio-framework-repo-scheduler-tests` | `ticket::physical::lost_physical_runner_restarts_one_watcher_generation` |

Use prototype locked Cargo check for the four directly changed packages before constructing the fresh scoped native entry. The existing direct command supports individual rows as `repo test-rust --no-merge --json <package>::<exact filter>`. Package batching through the Cargo adapter is also possible but the full CLI test is the largest of these checks.

The new process-level proof should create one closed immutable retained test fixture through the existing managed checkout fixture pattern, on a private scheduler directory selected by `SEMIO_SCHEDULER_DIRECTORY`. Reuse the physical scheduler test pattern for making two requests wait in the same queued job before admission. Start two exact filters in a single unique package, release the test scheduler's blocker, and check one physical Cargo session, matching job IDs, the watcher sharing flag and precise per-filter results. Exercise separate source generations, same-length mutation, parent replacement and cancellation in that isolated fixture. Verify returned process status and owner capacity history alongside the source checks. Keep this scratch proof independent of the protected release scheduler.

No new Rust tests were started during the mount review. Existing independent oracles and strict source limits are recorded in the implementation note.


## Physical two-client fixture refinement

Use the existing scheduler physical companion's typed ticket runner and bounded observer waits in a private scheduler directory. To queue two real retained CLI callers deterministically, hold the configured number of scheduler slots with low-reservation admitted sentinel tickets. The checked-in policy currently names eight slots. A sentinel performs no Cargo work and stops on a fixture barrier. Confirm both real clients have submitted and that their subscriptions refer to the same queued job before releasing a sentinel. Set one source digest, package, variant and language for both clients. Use two different exact filters of the same test binary so the merged request has one Cargo batch. Assert one real compile owner and two correct terminal responses, including the shared watcher result. A third test not selected by either client should fail if it ever runs.

Use a separate cancellation case with two attached callers already observed. The started harness can signal a filesystem barrier outside the held checkout through a declared runtime input. Cancel only the follower with `repo scheduler cancel <ticket>` against the private scheduler directory. Wait for its cancellation and release the harness barrier. Assert the runner survives and returns its own result, the follower is recorded as cancelled, and the isolated group leaves no live ticket. The owner-loss test remains a distinct case. Do not equate cancelling a watcher with stopping a libtest filter that was already included in the running batch.

The locked live check `20261220T142948221Z-795-7ozdsc` settled 101 in `semio-framework-value-snapshot-projection` before the new path was verified. Its complete recorded error output was the duplicate `shared_typed_root_projection` E0428 and the resulting package failure. No retained test or booking API error appeared in that run. No source was edited and no follow-up build, live installation, or rollout was started while reviewing the fixture.
