# Replica git-object backlog holds fleet stages

## Root cause
- Replication of `.git` is an intended feature: `shared-worktree/README.md` ("The root `.git` is shared by an allow-list": `HEAD`, `packed-refs`, `refs/**`, `objects/**` minus `tmp_*`, alternates, `*.lock`), plus packs, consolidation, the loose-drain/witness-pack machinery (`🪨️loose-drain`, `absorb_queued_loose`) and the git stage register. CLAUDE.md's "`.git` is never shared" concerns the repo's own git history (no commits/branches by agents), not the replica. Decision (1): keep it, do not remove.
- The apply order already put worktree before `.git` (schema-declared in `⚙️engine/🧪️tests/🧫️fixtures/🏷️apply-class.json`, `apply_class`/`applyClassV1`: 0 source and packs, 1 other worktree, 2 refs, 3 bulk `.git/objects/`). So (2a) needed no change; the vectors and both twins already exist.
- The actual gate bug: the attestation `queue.incoming` counted every queued row, and the readiness gate (`readyReplicaBacklogV1`, `replica-catching-up`) and launcher catch-up (`sidecarReplicaBacklogV1`) waited for that whole count, so 1 000 to 97 000 loose git objects (88 % / 69 % of recent events from g1-server / g1-m02, drained slowly last by design and by the absorb pass settling about 0) held every stage although the checkout was complete.

## Change
- Schema (`🩺️attest/🧬️schema`): `queue.checkout` (Count, EN+DE description) = queued rows outside `.git/` and outside the index realm.
- Producers: Rust `Replica::checkout()` (engine) + `checkout_path` (git crate), attester `Snapshot.checkout`, daemon fleet snapshot; TS `queuedCheckoutV1` + `checkoutPathV1`, attester snapshot/type/write.
- Consumers: `readyReplicaBacklogV1` and `sidecarReplicaBacklogV1` read only `queue.checkout`; absent (daemon on old code) means no wait. The stall watchdog still tokens the whole queue, so git progress counts as progress.
- README table row for `queue.checkout`.
- Machines pick the new attestation up when daemons restart on the new code digest.

## Tests
- Vector `checkout` in `🌿️git/🧪️tests/🧫️fixtures/🧭️pure.json`, checked by TS (`🧭️pure.ts`, with an independent regex oracle) and Rust (`the_pure_fixture_agrees_with_the_typescript_twin`): pass.
- Gate: ready tests (74 pass), catch-up tests (5 pass, new git-only case), attest Rust (23 pass); daemon crate `cargo check` ok.
- TS attest tests: 190 pass, 2 fail not caused by this change (a fixture lacking `latency`; a live-daemon retire test timing out under load 80). `cargo check` of the engine tests crate is blocked by another agent's in-flight edit in a `value-native` crate.
