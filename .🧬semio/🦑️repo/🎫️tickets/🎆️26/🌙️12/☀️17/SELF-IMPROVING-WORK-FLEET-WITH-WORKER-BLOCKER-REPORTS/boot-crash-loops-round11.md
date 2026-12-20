# Boot crash loops of worker sidecar roles, round 11

Paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/` (sidecar) unless noted.

## Cause (evidence: sidecars.json, sidecar-crashes.json, ready.json of g1-m03/m11/m13/m14, local snapshots)

1. The agent faults are import-time reads in the agent's closure, in the module's OWN schema: `test-rust` validates its policy against its own schema while loading (RepoError `test-rust-policy-violates-its-schema`), `green-generation` reads its own `schema.definitions.PredicateOrder.const` (m11: `REMOTE_OPERATION_POLICY_V1.dedicatedCommandTokens`). A replica holds code and schema JSON of one module at different states for seconds to minutes. The round-8 law test exempts own-module reads ("replaced together"), which is false on a replicated tree.
2. The sealed fallback existed for the agent launcher but did not hold, three defects:
   - A snapshot was chosen when it was intact against its seal, never when it imported. Snapshots are copies of live trees, so they carry skew: of 4 local snapshots, 3 fail the agent or ready import today (verified with bun). m14 entered snapshot fe7f1820f3e4 at 15:23 and the agent died there with the same `PredicateOrder` error; graph and pool died on ENOENT inside it.
   - Once on a snapshot the controller never left it for another one: a snapshot that crashes at start was re-run forever (m14: 53 crashes, ladder 300 s).
   - A snapshot pruned or without the entry (m03, m13: `Module not found .cache/f/k/8c3af72fb2f5/files/.../sidecar/🟦️.ts`) was still chosen/kept. The probe of the live tree imported only the agent module, not the readiness/graph/pool/spool modules the agent supervises as children (m14 `ready stopped: PredicateOrder`).
   - Only the agent role had a fallback; scheduler, cache, health, graph, pool, spool had none.
3. m03 and m11 "readiness loop not running" are the same family (agent crash loop: m03 12 crashes with the test-rust refusal and the missing snapshot entry, m11 13 crashes `dedicatedCommandTokens`). m13 `writeRemoteDemandV1` was a replica skew, export and importer exist now.
4. "readiness role ended with status 1" was opaque: the supervisor inherited the child's stderr and recorded only the exit code.

## Fix (one mechanism, every role)

- `🚦️ready/🪂️sealed-fallback/🟦️.ts`: `newestSealedSnapshotV1(root,live,{skip,probe})` requires intact seal, existing entry, not skipped and a clean import probe (at most `snapshotCandidates` probes); `probeLiveImportV1` takes several modules; pure `readySealedFailedV1`; the controller refuses a snapshot whose entry vanished or on which the role crashed at start twice (refused for `refusedMilliseconds`), moves to the next qualifying snapshot, else back to the live tree (`none`), and returns to live when the live probe is clean. Texts name the role (`{role}`). Schema `FallbackPolicy`: `snapshotCandidates` 3, `refusedMilliseconds` 30 min, `{role}` in EN and DE texts.
- `🟦️.ts` launcher: fallback for EVERY role (was agent only), probe over `SIDECAR_PROBED_MODULES_V1` (agent: agent, ready, graph, pool, spool), `ready.json` stamp and blocker report stay agent-only.
- `👷️agent/🟦️.ts`: ready supervisor uses the probed snapshot choice and `present`; the ready child's stderr is teed (log unchanged) and its cause line goes into `publishReadyCrashV1` (`💓️beat/📖️watch-status`, new optional `cause`): ready.json now says `readiness role ended with status 1: <cause line>`. The blocker report reads ready.json, so it carries the cause without changes in 📣️blocker-report (other agent's area).
- Law test: detector moved to `🤝️shared-worktree/🛡️resilience/🧪️tests/🔒️eager-reads/🧰️detector.ts` (replica law test imports it). New `🧪️tests/🔒️role-closures/🟦️.ts` walks the static closure of all 8 roles; known eager cross-module reads (30 rows) are the ratchet `🧫️census.json`: a new row or a fixed-but-listed row fails.

## Verification (bun 1.4.2, one file at a time, load 80)

- sealed-fallback tests 10/10 (vectors vs Python oracle incl. `sealedFailures`, probed snapshot choice with torn/missing/skip/bound, controller moves sealed to next to none to refused expiry for role `cache`, real supervisor and real launcher round trips; supervisor test also asserts the cause in ready.json).
- `🚦️ready/🧪️tests/🩺️crash-record` 2/2; replica `🔒️boot-schema-reads.test.ts` 3/3; `🧪️tests/🔒️role-closures` 2/2; `🫱️launcher-handover` 2/2.
- `🧪️tests/🔇️ready-silence-supervisor` second test FAILS at load 83 (restarted child killed by the 100 ms watchdog before it writes; the earlier rounds recorded this test flaky at load 114). Not shown to be caused by this change, not proven otherwise.

## Residual risk

- The 30 census reads and the own-module reads (green-generation, test-rust) are not removed; they are survived (fallback), not prevented. A tree whose snapshots all fail to import keeps the live tree and retries on the 300 s ladder.
- A sealed run whose failure is at run time, not import (ENOENT on `📥️inputs/💾️storage/🧪️fixture` seen in graph/pool on m14), is only caught by the start-crash rule.
- 🗄️cache not touched (coordinator). Whether cache role code needs anything: nothing found.
- m03, m11, m13, m14 pick this up on the next code adoption of their agent; no install needed (TS only). Not verified on a worker.

## Files

Created: `🧪️tests/🔒️role-closures/🟦️.ts`, `🧪️tests/🔒️role-closures/🧫️census.json`, `🤝️shared-worktree/🛡️resilience/🧪️tests/🔒️eager-reads/🧰️detector.ts`, this report.
Changed: `🟦️.ts`, `👷️agent/🟦️.ts`, `🚦️ready/🪂️sealed-fallback/{🟦️.ts,🐍️.py,🧪️vectors.json,🧪️tests/🟦️.ts}`, `🚦️ready/🧬️schema/🔣️.json`, `🚦️ready/💓️beat/📖️watch-status/🟦️.ts`, `🚦️ready/🧪️tests/🩺️crash-record/🟦️.ts`, `🤝️shared-worktree/🔁️replica/🧪️tests/🔒️boot-schema-reads.test.ts`.
