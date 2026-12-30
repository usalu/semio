# Bounded archive native tests

`semio-os-channel::large-document-archive::projected_archive_head_budget_matches_neutral_boundaries` passed 1/1 on the protected machine-state volume.

`semio-os-store-sync-tests-2::supersede_replay_tests::bounded_pair_preserves_history_and_uses_head_only_when_it_fits` did not reach its test binary. The compiler wrapper exited 1 compiling `serde_derive`, followed by the serde build script; Cargo output contains no underlying compiler diagnostic. The scheduler had reported critical memory/swap pressure before admission, but the observed log does not establish a cause. The lane was released.

The repaired hydration handoff retry remains pending while the prioritized mounted publication case runs. No cache was manually removed.

Static diagnosis: the sync test is correctly selected in its lib target and the fixture is directly included under `supersede_replay_tests`. The failed wrapper run stopped before project crate compilation; Cargo recorded no rustc diagnostic, signal, or OS error. Its lane event trail ends with successful syn and serde_core hits and no serde_derive failed event, which does not establish a cause. The earlier archive run compiled serde successfully. Retry after the prioritized mounted publication case.
