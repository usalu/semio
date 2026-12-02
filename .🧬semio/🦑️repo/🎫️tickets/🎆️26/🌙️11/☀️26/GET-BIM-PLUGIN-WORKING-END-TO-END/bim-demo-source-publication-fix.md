# Demo source-publication custody fix

The coordinator's symbolicated worker stack identified `MutationApplyEdit<BimPresence, BimPresenceMutation>::advance_impl` as the caller dropping the `RetainedCloneSourceAdmission<BimPresenceDiff, ...>`. `take_output` publishes a source in two actual turns: the first installs a pending destination while the admission still owns the original owner/lease; the second transfers them and makes the admission terminal. The previous advance path stored the first destination then immediately dropped the live admission and entered Plan. The close path had the same premature handoff.

Both paths now pass the edit's resident `self.source` as the destination and retain the admission until `terminal_is_empty()` before clearing it; only the normal path then enters Plan. A fixture-driven test pauses at the pending destination and exercises continue and cancellation with one-item grants, requiring funded retirement to terminal. A test-support-only observation exposes this pending state. The same premature completion in the outer paged preparation's mutation and snapshot source admissions was fixed with terminal gates. The focused native integration test is queued through the repo capacity guard; no runtime validation is claimed yet.

The first `repo cargo` attempt with an explicit `--features test-support` failed during workspace planning because the wrapper applied it to unrelated packages. A retry omitting that redundant flag reached planning but failed because the wrapper treated the selected package as outside the workspace for dev-dependencies. A third retry using the exact member manifest was admitted after 12 minutes but cancelled at repo setup, before Cargo planning or compilation, to preserve memory for the component link; the wrapper confirmed leases released. No custody test has executed yet.

After the component links, rerun with:

```sh
SEMIO_SOURCE_SNAPSHOT_MODE=off repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️one-item-owners/📦️packages/🦀️rust/Cargo.toml' --test mutation_apply mutation_apply_retains_two_turn_source_during_continue_and_cancel -j 1
```
