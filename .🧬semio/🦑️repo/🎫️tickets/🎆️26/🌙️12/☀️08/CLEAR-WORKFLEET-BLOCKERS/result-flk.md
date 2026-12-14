# Result FLK (replica scenario flakes)

## Done
- a_slow_disk_applies_at_least_eight_times_faster: the modelled flush no longer sleeps. `ApplyState::charge_flush` (debug only, 🛬️materialise/🧱️partial) counts virtual disk time: one flush per row when applied alone, one per pool wave when staged. The test asserts the counted clock (today 9600 ms, staged 300 ms), not wall time. Product files: partial/🦀️.rs, engine/🛬️follow/🦀️.rs (sleep replaced by charge; release builds unaffected).
- the_whole_repository_file_compiles_and_stays_fast_on_many_paths: `Ignore::candidates()` and `rule_count()` count matcher work units; the test bounds tries by one per rule per distinct name/directory (cache guard) instead of a 5 s wall limit. Product file: boundary/🙈️ignore/🦀️.rs.

## Verified by
- boundary test 3/3 green under load (load avg ~30); slow-disk green (300 ms vs 9600 ms); scenarios target 125 passed / 0 failed once (93 s, loaded machine); a_burst_of_peer_deletes 10/10 green solo-run under load.

## Not done
- a_burst_of_peer_deletes: one whole-target run failed (124/1) NOT at the quarantine assertion but at test line 356, `fs::remove_dir_all(sa.worktree/"d")` -> NotFound: peer a own worktree dir `d` was already gone after its first publish_all and b first follow_once. Cause unknown (nothing in follow/fold/gate/judge is time-budgeted; follow_once is unbounded; no code that deletes in a worktree from b). Not reproduced in 10 solo runs and 2 further whole-target runs (125/0). I added a DIAG panic message to that unwrap (worktree existence, entries, findings) so the next occurrence names the cause; no product change for this test. Next step: loop the whole scenarios target until DIAG fires.

- Isolation (coordinator hint): fixture names were already unique (pid+nanos+counter), no test removes a shared parent, statics are path-keyed; the NotFound is therefore most likely an outside sweeper of the system temp dir. Fixture root moved to CARGO_TARGET_TMPDIR (fallback temp_dir) in the engine scenarios `temp()`; 3 whole-target runs green after (125/0 each). Unproven, since the flake was never seen twice.

## INSTALL REQUEST (FLK)
Product files changed (debug-only/test-support counters): 🛬️materialise/🧱️partial/🦀️.rs, ⚙️engine/🛬️follow/🦀️.rs, 🚧️boundary/🙈️ignore/🦀️.rs.
