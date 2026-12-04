# Guarded Acknowledgement Test Targets

Read-only source and manifest inspection; no builds were started. The framework workspace manifest is C:/semio/🧰️framework/Cargo.toml; the OS plugin workspace manifest is C:/semio/Cargo.toml. Use a shared target directory G:/t/actor-wire and sequence these after existing work to avoid competing compilation.

## Framework workspace

- semio-framework-job-context, feature testkit, integration target original-native-progress: component_owner_succession::successive_component_owners_reclaim_their_settled_scope_rows.
- Same package and feature, integration target original-return-and-retirement-contracts: law_1::actual_source_holds_leave_real_quantum_one_usable_and_never_reissue_return_credit.
- semio-framework-actor-retained-context, library test actor_return::tests::retained_owner_returns_and_lends_again_on_every_later_turn_within_a_small_turn_grant. Its dev dependency enables job testkit.

```powershell
repo cargo --store=shared --configuration=prototype -- test --manifest-path C:/semio/🧰️framework/Cargo.toml --target-dir G:/t/actor-wire -p semio-framework-job-context --features testkit --test original-native-progress --test original-return-and-retirement-contracts
repo cargo --store=shared --configuration=prototype -- test --manifest-path C:/semio/🧰️framework/Cargo.toml --target-dir G:/t/actor-wire -p semio-framework-actor-retained-context --lib actor_return::tests
```

## OS plugin workspace

- semio-plugin-reactor-turn library module command_ingress_turn::liveness_tests covers five affected tests: presence_owners_close_after_paid_page_and_fault_release, actor_close_retires_partial_ingress_on_the_original_source, withdrawn_empty_page_cancels_the_partial_ingress_loan, pinned_ingress_lane_resumes_partial_lend_with_one_source, and empty_ingress_eventually_lends_under_a_small_same_source_grant.
- semio-plugin-tests-05-2 library module reactor_turn_test_hosts::reactor_turn_unit_1::invocation_failure_laws covers original_failed_open_keeps_the_paid_domain_through_ingress_retirement, original_guest_failure_debit_interrupted_output_retirement_holds_the_exchange_until_terminal_empty, and original_guest_failure_debit_failed_ingress_retiring_lane_returns_same_three_causes_after_paid_close. This package enables original-actor-context-testing on its reactor-turn dependency and compiles semio-plugin-testing-caller as a dependency.

```powershell
repo cargo --store=shared --configuration=prototype -- test --manifest-path C:/semio/Cargo.toml --target-dir G:/t/actor-wire -p semio-plugin-reactor-turn --lib command_ingress_turn::liveness_tests
repo cargo --store=shared --configuration=prototype -- test --manifest-path C:/semio/Cargo.toml --target-dir G:/t/actor-wire -p semio-plugin-tests-05-2 --lib reactor_turn_test_hosts::reactor_turn_unit_1::invocation_failure_laws
```

These commands execute entire specified modules or integration targets, avoiding repeated builds for individual test filters. Cargo execution and outcomes are unverified.
