# Replica: Hold Puts of Committed-Ancestor Content

## Gap
`ringVerdictV1` (`🤝️shared-worktree/🎣️tiers/🟦️.ts`) holds an incoming put only when its content is in the recent-hash ring of the path (`RECENT_HASH_RING_POLICY_V1`, bounded depth). `olderCopyVerdictV1` decides by mtime against the entry's base time. Neither catches a peer that republishes a weeks-old blob. On 2026-12-14 the replica applied three of them over newer HEAD content:
- `🚪️io/💾️binary/📸️snapshot/🦀️.rs`, identical to commit `01324745f808` (2026-11-22)
- `🚪️io/🔤️base64/🦀️.rs`, identical to `4061a9d158ad` (2026-12-06)
- `📡️replication/📡️wire/🕹️interaction/🦀️.rs`, identical to `c2477fa4da59` (2026-11-08)

Each one broke the build of every machine (E0599 `decode_pack_from_source`).

## Design
1. **Schema:** add `AncestryPolicy` to `🎣️tiers/🧬️schema/🔣️.json` with `maxCommits` (scan depth) and `enabled`. Add an `AncestryCase` fixture table: head blob, incoming blob, the blobs of the path in history, and the expected verdict.
2. **Pure verdict:** `ancestorPutVerdictV1(head, incoming, base, ancestors: ReadonlySet<string>, reassert): "apply"|"hold"`. It returns `hold` when the incoming content is not the head, is in `ancestors` (blobs the path held in commits reachable from the archivist `main`), and its base is absent or is not the head. It applies when `reassert` is set, which is an explicit user restore. It goes next to `ringVerdictV1`, uses the same type of result and is reached at the same point.
3. **Ancestry source:** behind an interface `PathAncestryV1 { blobsOf(path): Promise<ReadonlySet<string>> }`, implemented with `git log --format=%H -n <maxCommits> -- <path>` plus `git rev-parse <commit>:<path>`. It is called lazily, only for a put that the ring did not decide and whose base is not the head, and the result is cached per path until `main` moves. Git blob ids are SHA-1 over `blob <n>\0` + content, so a put is compared by computing that id from its bytes once.
4. **Materialise:** in `🔁️replica/🛬️materialise/🟦️.ts`, after the ring verdict, a `hold` writes a held row and emits a `held-ancestor` event (en/de) naming the path and the commit the content matches. It does not overwrite the file.
5. **Rust twin:** mirrors the verdict and reads the same policy, as the ring already does.
6. **Tests:** a language-agnostic fixture table, a Python oracle (`git hash-object` as the third-party reference for blob ids), the TS test and the Rust test. Add a replica test that replays exactly the three blobs above and asserts `held-ancestor` and an unchanged file.

## Effect
A peer whose tree is weeks behind can no longer revert committed work across the fleet. A genuine revert needs an explicit `reassert`, which is a user action.
