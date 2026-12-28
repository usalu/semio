# CAD core fleet handoff audit (2026-12-28)

## Finding

Run `20261228T065213674Z-85393-qx3jlz` was accepted by `g1-m22`, but its log remains in checkout admission. It repeatedly reports that the worker is catching up; the detail is `g1-m01 105:349787 > ?, g1-m02 122:124545 > ?, g1-m03 130:151602 > ?, g1-m04 140:684748 > ?, g1-m05 76:1100904 > ?, g1-m06 145:791614 > ?`. The worker-side 8 second wait reaches five seconds and then resets in another attempt. There is no Cargo compile or link output in the post-acceptance log, so this run has not begun the Rust build.

The official worker status is not equivalent to serving this request cut. `repo fleet status --origin=g1-m22 --section=workers` reported a ready record and `serving.serves=true`, but also a stored failure: `Frozen release Cargo preflight failed: invalid process.source.unresolved-module {"file":"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🦀️.rs","module":"peaks"} (reference 766da556)`. At one sample the worker served `reason=previous` while promoting a newer generation; an earlier coordinator sample showed `reason=sealed` with the same saved fault. Therefore “ready”, “serves”, or “sealed” alone does not clear this preflight failure or establish cut coverage.

Authenticated, read-only `repo fleet mesh call g1-m22 read` of the current worktree returned both source files with no refusal. The exact peer bytes match the caller live tree:

- `🦀️cargo-grant/🦀️.rs`: 33,756 bytes, SHA-256 `dc41697dd03e0cf96d0c57decf108fcd1f85e2d7710b9ba1cfa11608229612bb`.
- `🦀️cargo-grant/📈️peaks/🦀️.rs`: 5,399 bytes, SHA-256 `e7d2e2ad00a1d6ffad547efde1f570399e4599ffe0c460fe4b9e73a96b55066d`.

This rules out a missing file in the presently readable peer worktree. It does not prove that the frozen preflight input included that child, and it does not prove that the worker has published a fresh replica cut. The defect is therefore in frozen-source/preflight-to-worker-ready handoff, or an older frozen cut, rather than the current parent/child source bytes.

## Source explanation

`awaitCheckoutRevisionV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts:221` polls the worker cut. When it is absent, `checkoutTestBehindDetailV1(need, undefined)` prints `?` for every needed origin and the worker returns a bounded behind refusal. The caller retries; for this pinned worker that accounts for repeated 8 second admission attempts, not Cargo progress.

The active cut reader is `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts:60`. It reads `.cache/f/replica-cut.json`; absent, oversized, invalid, schema-mismatched, or older than 30 seconds yields `undefined` (lines 21, 54–66). Mesh read correctly refuses that protected runtime record, so this investigation could not distinguish those cases. The native source resolver at `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts:72–90` does support a `#[path]` module and resolves it relative to the parent; the live peer tree proves the named path exists. No current-source resolver bug is established from this evidence.

## Safe next check

Do not treat another acceptance on `g1-m22` as evidence that the gate is repaired. The non-disruptive qualification is to re-read the official worker status and require the frozen Cargo preflight fault to be absent, then verify the worker advertises a fresh cut covering the exact request before submitting a fresh CAD build. If the promotion fault clears but the cut remains unavailable, the scheduler/worker diagnostics must expose why `.cache/f/replica-cut.json` is not being published; mesh cannot read that protected file. An alternate worker is usable only if official placement evidence shows it covers the same request cut. No restart, cache/hold/job mutation, build retry, or source edit was performed here.

## Evidence commands

- `repo tools exec --light python -- -c '...'` read run `20261228T065213674Z-85393-qx3jlz` and the live parent/child digests.
- `repo fleet status --origin=g1-m22 --section=workers` returned the saved unresolved-`peaks` preflight fault and serving state.
- `repo fleet mesh call g1-m22 read --input={"paths":["🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🦀️.rs","🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/📈️peaks/🦀️.rs"]}` returned both exact matching files.
- `repo fleet mesh call g1-m22 read --input={"paths":[".cache/f/replica-cut.json"]}` returned `protected`.

### Follow-up mesh status

Authenticated status `20261228T074941058Z-42161-o90jh4` reported an alive native daemon with a fresh process heartbeat and a December 21 binary timestamp. It reported the ordinary replica status and checkpoint at about 51 seconds old. Those are different records from the admission cut. The current native and TypeScript cut publishers both target a two-second heartbeat with a 30-second validity window, so the ordinary checkpoint age does not establish a cut failure by itself. The remote native implementation or its exact cut publisher revision has not been validated. The source-reader report also showed unrelated fleet status enum drift and a CAS policy mismatch. No protocol or runtime assumption was relaxed.

The repository history comparison `20261228T075851243Z-67320-8r5bob` shows that the December 21 source already wrote a cut at the end of normal turns. By December 25 the native publisher gained a separate heartbeat for long publish passes that do not apply changes. That change is relevant to the active unknown-cut symptom, but the workstation's exact running binary digest has not been mapped to a source cut, and a bounded authorized log read did not disclose a matching failure. No runtime was restarted.

