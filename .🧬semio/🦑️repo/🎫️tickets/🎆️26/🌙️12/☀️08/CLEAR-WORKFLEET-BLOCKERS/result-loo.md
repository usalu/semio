# Lane LOO result (12/12 06:3x): loose-object replace branch

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica`.

## Done
- A loose object is a SHA-1 path `.git/objects/<2 hex>/<38 hex>` (`looseObjectIdV1` / `loose_object_id`): the path is the object id, so other bytes at the same path are the same object (zlib level / writer differences), never a conflicting edit. Policy is a path predicate that already exists in the packgate (no new declarative policy).
- TS `🛬️materialise/🟦️.ts`: a put onto a loose-object path never loses (`lose=false`) and never takes the older-copy branch, so no `keepLost`, no `kept`/`held-back` event, no conflict row; the inbound bytes install and the register row is the head, so nothing publishes back. Import of `looseObjectIdV1` added.
- Rust `⚙️engine/🛬️follow/🦀️.rs` `put`: `object = loose_object_id(path).is_some()` skips `is_older_copy`, `merge_local`, `hold_back` and `keep_lost` (twin); import added.

## Verified-by
- TS `🧪️tests/🪨️loose-equal.ts` via `repo test-file`: 1/1 pass (5 expects).
- Rust `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-replica-engine --features testkit --test scenarios a_loose_object`: 1 passed, 0 failed (needs `--features testkit`: a peer gated `fold_testkit`, without it the target does not compile).

## Not done
- No shared fixture (the rule is one path predicate; the vectors `objectIds` of `🧷️packgate/🪨️loose` cover it).
INSTALL REQUEST (LOO): TS replica daemon (`🛬️materialise/🟦️.ts`) and native replica engine (`⚙️engine/🛬️follow/🦀️.rs`), with HEL/RVT.
