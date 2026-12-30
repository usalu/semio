# Targeted retained Rust test route

Read-only inspection; no test or build was run. The native `repo test-rust --retained=<64-hex-digest> <crate>::<module>::<test>` owner exists even though `repo test-rust --help` does not list the retained option. The native parser requires `--retained` without `--no-merge`. It acquires the managed checkout ledger, verifies a closed snapshot with Cargo manifest and lock, runs metadata in the held cut, schedules an exact package/filter and rechecks the cut around the Cargo child. Its retained request policy explicitly selects **isolated** store, prototype configuration, no offload, `--offline --locked`, and an exact test harness filter. It avoids the generic task graph, but does not reuse the existing release compiler lane by contract. Missing isolated registry dependencies cause an offline failure rather than a fetch. No evidence establishes that this host has all required isolated dependencies or that the installed binary and all native policy/receipt checks will admit the cut.

Candidate commands, run separately to avoid assuming mixed-package filter behavior:

```text
repo test-rust --retained=b05d6bc68489c1789aa12801ee7ac87cef7a2f9c03ebaa8fdb5444a000abca34 semio_os_store_tests_03::store_unit_tests::transition_replay_candidate_proves_only_a_unique_exact_undo_or_redo_row
repo test-rust --retained=b05d6bc68489c1789aa12801ee7ac87cef7a2f9c03ebaa8fdb5444a000abca34 semio_os_store_tests_03::store_unit_tests::transition_ledger_mutation_paths_invalidate_original_custody
repo test-rust --retained=b05d6bc68489c1789aa12801ee7ac87cef7a2f9c03ebaa8fdb5444a000abca34 semio_os_vcs_tests::history_ledger::history_read::tests::original_history_read_work_preserves_actual_source_and_alias_receipts
repo test-rust --retained=b05d6bc68489c1789aa12801ee7ac87cef7a2f9c03ebaa8fdb5444a000abca34 semio_os_vcs_tests::history_ledger::history_read::tests::original_history_reads_keep_forward_backing_and_refuse_each_denied_currency
repo test-rust --retained=b05d6bc68489c1789aa12801ee7ac87cef7a2f9c03ebaa8fdb5444a000abca34 semio_os_vcs_tests::history_ledger::replacements_tests::exhausted_comparison_stamp_never_wraps_to_live_authority
```

The three involved test source files in cut `/Users/ueli/.l/3f08/c/b05d6bc68489` are byte-identical to their live counterparts as of this inspection. This does not establish that all dependencies are unchanged or that the tests compile; each returned verdict must be checked. Retained testing is a prototype test build even though that cut supplied a release production build.

Owners: `🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:35–66,272–326`, `⌨️command/merged.rs:110–142,260–312`, and `🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🧬️schema/retained-test.json` under `🧰️framework/🛍️products`; Store and VCS companion test crate roots define the module paths shown above.
