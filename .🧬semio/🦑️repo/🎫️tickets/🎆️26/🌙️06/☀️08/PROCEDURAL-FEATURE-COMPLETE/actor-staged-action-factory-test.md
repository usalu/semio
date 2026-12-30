# Staged action factory regression

The new law `plugin_builder_contract_tests_3::staged_action_reuses_its_original_factory_across_funded_turns` invokes the existing mounted `ContractApp::dispatch_action` route with its original caller, source ingress, action producer, catalog qualification, wire admission, operation settlement and funded close. It is separate from the keyed runtime-originated verb fixture. The app fixture's opt-in thread-local probe supplies two distinct non-zero static factory objects, both delegating to the established TestApp action bridge. It returns A before the first actual producer admission and would return B on any later factory lookup. This allows an unfunded early selection while ensuring that rereading after admission changes the factory identity. The law requires an actual producer admission and no later lookup. The production action, factory, catalog, verb and continuation checks are unchanged.

The portable JSON fixture names the action and expected counters. A standard-library source and fixture check passed (`repo tools exec --light node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/actor-action-factory-source-check.mjs`, run `20261227T060545340Z-49757-gs7lj7`). It verifies source wiring and fixture structure only; it is not a Rust typecheck or runtime test. `repo limits` reported nothing near or over for the five Rust paths. The optional rustfmt parser request was canceled while still waiting for machine capacity, before it ran, to avoid competing with active work.

The exact canonical runtime check, not launched during the active native queue, is:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path Cargo.toml -p semio-plugin-tests-16 --lib plugin_builder_contract_tests_3::staged_action_reuses_its_original_factory_across_funded_turns -- --exact
```

The Rust law has not yet been compiled, executed or demonstrated red against the pre-fix caller. Its runtime result, type correctness, and end-to-end browser effect remain unverified; the source check is not a substitute.
