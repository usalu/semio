# Worker `dependencies` stage and transient lock drift (2026-12-19)

## 1. Is the root `bun.lock` consistent?

Yes, at 13:35 CET. The repo's own frozen-lock comparison (`javascriptStaleLockTextsV1` of `⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync`, the function `repo preflight`, `repo land` and the worker install use) reports 0 stale scopes over 333 lock inputs. `bun.lock` (mtime 12:36) needed no regeneration, so `repo dependencies lock` was not run (never hand-edited either). The workers failed because they saw the pair (member manifests, lock) mid-replication or mid-rewrite: the lock and the `package.json` files reach a worker file by file while their author rewrites them one after the other.
Evidence: g1-m11, g1-m14, g1-m15 left the lock failure on their own once their replica held the settled pair; g1-m07, g1-m10, g1-m13, g1-m16 still reported it at the same time.

## 2. Fundamental fix: bounded lock hold

Before: any incoherent look at the live pair made the `dependencies` stage fail (3 attempts) and the worker `degraded`, withholding graph, typecheck, test and run, although a good installation existed.

Now (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧷️lock-hold/`):
- While the live pair is incoherent (repo's own comparison, probed at most every 3 s), the stage that installs dependencies counts for the digest it last passed for. It stays current, the worker keeps serving its last good installation, no attempt is spent, no capability is withheld.
- Bounded: 15 min from the first incoherent look (`holdMaximumMilliseconds`), then the live digest counts again and the stage fails for real with the existing refusal that names `repo dependencies lock --scope .`.
- A worker whose stage never passed has nothing to hold and follows the live pair. A pass that was invalidated is not held.
- Progress: bilingual lines `held`, `released`, `expired` through the ready `say` port.
- Wiring: `readyDigestsV1`'s combination is now the exported `readyCombineDigestsV1`; `measure` in `createReadyPortsV1` applies the hold after hashing (`🟦️.ts`).
- Schema first: `🧬️schema/🔣️.json` (policy, texts); registered in the derived schema-document index shard `…/🗂️schema-document-index/…/📚️library.json`.
- Tests: `🧪️vectors.json` (hold, digest, transition; independent Python model `🐍️.py`), `🧪️tests/🟦️.test.ts` (vectors vs TS vs Python, real probe on a temp checkout against the repo's comparison), `🧪️tests/🔌️ports.test.ts` (real ports: held while incoherent, released when agreeing, cold worker follows live). All 6 pass; stage-plan, stage-completion, source-in-flux and degraded suites still pass.
- Not done: no wait inside `repo dependencies sync` itself (the stage-level hold makes it unnecessary for workers; a cold worker still retries by backoff); no flux-style classification of the refusal text (the hold covers it and a stale lock older than the flux window should be a real failure).

## 3. Rollout

- Promotion: `SEMIO_REPO_SEAL=promote ... repo doctor --only=tools --language=en` exit 0, sealed snapshot `b82609c09202`.
- `repo fleet collect --all --what=implementation` then `--what=implementation-refresh` (the latter timed out at 170 s of my wait, 14 workers answered, m08 failed). Refused/not promoted: m02 (promotion lock busy), m06 and m08 (`no sealed group covers its kernels`, a peer's half edit in `🧾️generation/💾️storage`), m21 (no repo binary).
- Result 14:00 CET (`fleet why-not-ready`): reports ready: g1-m02, m03. Ready but degraded only in stage `tools` (withholds `tools`, not `run`): g1-m07, m11, m13, m14, m15 (cause `Fixed current dependency installer failed (reference 5317b43e)`, a different fault, see below). So 7 workers are `run`-capable, one short of the target 8.
- Still not ready: m10 (still on old code, lock failure; takes the refresh next round), m17 (`replica-catching-up`), m04 and m16 (`Directory partition capacity exceeded c420ba58`), m12 (fixed.dmg held), m20 (repo-mcp stage CLI help error), m06/m08 (sealed group missing), m21 (Node provisioning), m01 (record expired).

## 4. Next

1. Rerun `repo fleet collect --all --what=implementation-refresh` once m10 and m17 answer; either becoming ready gives 8 `run`-capable workers.
2. Investigate `Fixed current dependency installer failed (reference 5317b43e)` (stage `tools` on m07/m11/m13/m14/m15) and `Directory partition capacity exceeded (c420ba58)` (m04, m16); both are independent of the lock.
