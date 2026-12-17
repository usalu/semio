# s3d-latency report (lane s3d-latency)

## Measured (current tree, `editor-gestures` test target of `semio-s-artifact-puzzle-3d-editor`)
Command: `T/native-tests.sh` variant without `--locked` (the 3D `Cargo.lock` is stale and refuses `--locked`), LANE=perf, 5000 MB.
- Law `one_mutation_publishes_in_a_bounded_size_independent_number_of_host_turns` FAILS.
- Ladder turns (total turns minus worker turns): translate 9, delete 9, identical on 1-object and 180-object scenes (size independent). Ceiling 8. Raw turns: translate 25 (16 worker), delete 20 (11 worker).
- So neither 14/16-17 (old report) nor a pass (lease-bound report): current state is 9, one over the ceiling.

## Root cause analysis
Per-turn item grant is 64 (INTERACTIVE_COMPONENT, mirrors the browser host grant, so it must not be raised).
Translate ladder: turn 1 dispatch; turns 18-19 receiving-scope Store run (each stops with 8 items left, below receiving headroom); turns 20-23 result-page acknowledgement (protocol bound); turns 24-25 retirement.
Instrumented Store run: the ~103 items the receiving run needs are almost all one-item `PreflightingCommit` steps (~56 of them), i.e. the canonical edit digest (`advance_digest`, seal cursor in `store/engine/bundle`) is advancing in narrow 256-byte windows, one item each, instead of the wide window (up to 16 KiB, `ArtifactCanonicalEditSealCursor::work_window`). Plus ~16 fold/close items. If the digest ran wide, the receiving work would fit one turn (saves turn 19, giving 8).
Not confirmed: whether the wide quote is refused (`with_effect` returns None -> narrow fallback) or `chains()` is false in the Count/Hash phases. A `B54DIGEST` probe was added to decide this and its result did not arrive (build queue 4+ hours).

## Status
No fix landed. All debug tracing (B54PUMP, B54STORE, B54DIGEST) was REMOVED from framework files; both touched files are byte-identical to the index again:
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs`
Next step: check in `advance_digest` window selection (`bundle` PreflightingCommit digest block, `seal/🦀️.rs` `chains`/`advance_window`) why steps run narrow, make Count/Hash phases chain, then rerun the law.
