# g1-m11 Replica Engine Diagnostic — December 13

Read-only inspection; no worker restart or source changes. `repo fleet status --json --origin=g1-m11 --section=workers` at 21:17 UTC reports attempt 822 in repo-mcp backoff, 0 ready workers, and last disk sample 4,348,043,264 bytes free. The machine is alive but not ready.

The shared authoritative failure excerpt `/Volumes/semio-store/v1/origins/g1-m11/ready-log-repo-mcp-failed.txt` is stamped 21:15:43 UTC; it reports the stage started 21:04:14 UTC and compiled captured source cut `/Users/ueli/.lv/o/3f08/c/619e2084def2`. Its complete Cargo log is on the worker at `/Users/ueli/Documents/semio/.cache/b/r/m/u/l/qb5ffb6/semio-cargo-logs/cargo-artifacts-Lelc99.log`; the shared excerpt contains all three compiler errors. It says 185,661 inputs were unchanged on that worker’s live tree at completion; that does not attest this coordinator tree.

- E0432 at `🔁️replica/⚙️engine/🦀️.rs:6`: nine imports absent from `semio_framework_replica_tiers`: echo_revert_verdict, echo_revert_window_seconds, minimum_publish_code, publish_check_seconds, publish_gate_verdict, EchoRecord, EchoVerdict, PublishGate, PublishObservation.
- E0432 at `🔁️replica/⚙️engine/🛬️follow/🦀️.rs:5`: EchoRecord absent from the tiers root.
- E0599 at `🔁️replica/⚙️engine/🦀️.rs:269`: `Faults::resolve_publish_held` absent.

Current coordinator `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🦀️.rs` SHA-256 `c77462dfe50c1e44d9c1de4460a9bca5a090d5f79657d5f432fd90e4ff0ad763` contains the nine public declarations at lines 301–350. Coordinator `🔁️replica/⚙️engine/🚧️faults/🦀️.rs` SHA-256 `035fb4b06d85bbd21832bd50e8a5039872d1fef7ca2b706160950d3832e019e1` defines the method at line 37. Coordinator engine SHA-256 `36fcf96d92e22803199ec01a58c878c1bcf195bc72f809b1e6335f569aeb0175` uses them at lines 7 and 343. Thus the specific missing declarations exist locally now, unlike the worker cut as diagnosed; no current source-coherent successful compiler run or replication convergence is established. Source file contents may change concurrently.

The same worker record reports 40 repo-mcp failures over 12 hours. g1-m01 has a stale readiness beat and a duplicate hostname with g1-m19 according to `repo fleet status --section=workers`; its presence is not an eligible ready worker.
