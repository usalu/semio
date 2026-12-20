# Worker implementation refresh (2026-12-19)

Roots: `B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `S` = `B/🏛️sealed`.
Read first: `play-fanout-workers.md` 12-13, `promotion-priority.md`, `promotion-candidate-probe.md`, `worker-setup-failures.md` (`sealed-promotion-latency.md` is not in the ticket folder).

## Root causes

1. A worker command only promotes a drifted tree when the newest local change of the drifted paths is `settleMilliseconds` old (120 s ordinary, 20 s for a readiness stage; `sealedExplicitActionV1`). With dozens of agents the replicated tree is never that quiet, so the worker keeps the old snapshot until `agedMilliseconds` (4 h) and, under `repo`, its resident host service stays on the old door digest (the service identity is the sealed door digest), hence the stale `shell/🟦️.ts:54` frame.
2. `fleet collect --what=implementation` imports the ready role, which imports `disk-watermark/🟦️.ts`; that module validates its authored policy at import time against a closed schema. A peer landed `floor` and `images` as required in `disk-watermark/🧬️schema` before `🔣️.json` carried them (and code/policy are never of one version on every machine), so every importer threw `disk-watermark-policy-invalid: /floor is required`.
3. No verb made a worker promote and then drop its resident service; the remote-operation `run` request carried no implementation requirement, so stale code executed it.

## Changes (schema first, vectors + independent oracle)

1. Bounded deferral. `S/🧬️schema/🔣️.json` + `S/🔣️.json`: `promotion.deferMaximumMilliseconds` 1 800 000 and `promotion.stage.deferMaximumMilliseconds` 600 000. The check record gets optional `driftedSinceMs` (first check that saw the drift against the running snapshot; written by `🚦️trampoline/🟦️.ts`). `sealedExplicitActionV1` (`S/🟦️.ts`, live code on every start, so it reaches workers by replication alone) promotes an unblocked drift older than the bound although the tree never was quiet (stage: synchronous, `tooling` capacity class; ordinary: the detached coherent-group promoter). Blocked trees still keep the snapshot. Tests `S/🧪️tests/⏳️drift-deferral/` (2114 worlds, Python oracle `oracle.py`, stored vectors, Ajv policy shape), existing SQL model in `🗂️store` still passes.
2. Schema evolution. New `🧰️framework/🔨️modules/🧬️schema/✅️validator/🌱️evolution/🟦️.ts` (`evolveToSchemaV1`): fills schema defaults, drops unknown properties of closed objects, waives required root properties without default (reported). `readDiskWatermarkPolicyV1` uses it, so `/floor is required` no longer bricks any importer. Tests `🌱️evolution/🧪️tests/` (8 vectors, Python oracle, Ajv).
3. Request floor. `B/🌐️remote-execution/🚀️offload/🛰️remote-operation`: schema `Request.implementationFloor {digest, promotedAtMs}`, policy `implementationFloor.operations ["run"]`, fault `implementation-stale` (en/de). Client attaches the floor (`🪜️implementation-floor/🟦️.ts`, reads the sealed door pointer). Worker `begin` (after the replica holds the cut): at the floor (same digest or promoted at/after) executes; below it promotes through the existing single-flight `promoteImplementationV1` (promote mode, never deferred by quiet) and re-checks; still below refuses with `implementation-stale` (scheduler tries the next worker). Wired in `🔬️checkout-test/👷️worker`. Tests `🧪️tests/🪜️floor/` (Python oracle, schema, begin behaviour).
4. Collect class `implementation-refresh` (`B/🧺️fleet-collect/🔁️implementation-refresh`, schema `explicitClasses`, `--what` catalogue values, help fixtures, class-set vectors): runs the `implementation` promotion and then retires every resident host service generation that started before the promotion ended (`liveGenerationsV1` + `retireHostServiceV1`, SIGTERM drains). Tests `🧪️tests/🔁️implementation-refresh/` with Python oracle.

## Known limits

- A worker still on old code refuses a request that carries `implementationFloor` (closed request schema) and does not know the class `implementation-refresh`; refresh those first with `--what=implementation` (and `stale-daemon`), as before.
- `readyRepoBinaryV1` still lives in the heavy ready module that `implementation` imports lazily; the tolerant policy read removes the observed failure, a light extraction remains a follow-up.

## Rollout and verification

See the end of this file.

## Results (11:00 to 12:50 CET)

Tests (all through `repo test-file`): `⏳️drift-deferral` 5 pass; `🔁️implementation-refresh` 6 pass; `class-set.test.ts` 5 pass; `🗂️store` (existing independent SQL model, unchanged) pass; `🌱️evolution` 3 pass; `🪜️floor` 5 pass. The disk-watermark suite and the pre-existing `🛰️remote-operation/🧪️tests/🟦️.ts` did not give a verdict from my change: the latter fails two tests on peers' half-landed edits (`fallback.variable` required by the schema but absent from the policy instance, `headroomMegabytes` 6144 vs vector 12288), unrelated to the floor; the disk-watermark run was still queued behind the host load when I stopped.

Promotion: `SEMIO_REPO_SEAL=promote ... repo doctor --only=tools` exit 0, snapshot `b82609c09202`.

Delivery: `repo fleet collect --all --what=stale-daemon,implementation` (non-dry): no `disk-watermark-policy-invalid` any more. Answered within the 15 min request validity: g1-m17 and g1-m02 (promotion ok, snapshot reported fresh; both show replica backlog/`publish-lag`, so their live tree was behind), g1-m06 (promotion refused by a peer's half edit in `⚡️caching/🚀️bootstrap/📦️dependencies/🧾️generation/💾️storage/🟦️.ts:8`). Expired unpicked (workers busy, ready loop not reaching the pickup): m04, m07, m10, m11, m12, m13, m14, m15, m16, m20 (m01, m03, m05, m08, m18, m19, m21 not answered either). `implementation-refresh` is not yet known to those workers (old class set); they take it after their first `implementation` run.

Verification: `repo fleet run --on=g1-m03 run --exclude-dependencies @semio-tech/semio-tech-play:component-pass-process-extension-concrete` was declined (`remote-operation/behind`: the replica of m03 did not yet hold the requester's cut), on m02 `queue-timeout`, on m17 `replica-catching-up`. So the absence of the `shell/🟦️.ts:54` frame on a worker is NOT yet demonstrated; it needs the worker replicas to catch up (not an implementation problem) and then one `--what=implementation-refresh` round per worker.

Next: when replicas are caught up, `repo fleet collect --all --what=implementation-refresh --wait=1500`, then rerun the verification command; adopt the coordinator generation b427daa65cc1 via the existing mesh adopt after that.
