# Stale Cargo locks on live, 23 December 2026

## Real or artefact
Real. Cargo itself (offline, into a scratch copy of each lock, live untouched) rewrote 152 of the 231 locks it could resolve. Nothing overlay-related is involved.

| Figure | Value |
| --- | --- |
| Workspaces with a lock (root left out of the figures below) | 300 |
| Stale by the stricter check | 183 (all below `✏️s`, plus one generated capture that can be ignored) |
| of which refreshable offline with no registry change | 148 |
| of which only drop registry entries (`grid`, `taffy`), needed | 3 |
| of which need new registry packages (`✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math`) | 1 |
| of which the hub's offline store cannot resolve | 30 |
| Old check (`repo stage lock --stale`) | 78; on the 216 resolvable locks compared it found 59 of 143 changes |
| New check, same comparison | 143 of 143, 0 false findings (`fleet-native-lock-validate.ts`, run on 272 rows) |

## Why they went stale
- Nothing obliges anyone to refresh the lock of a dependent workspace. `repo stage lock <stage>` regenerates all dependents, but the land gate checks only the changed manifest's own workspace and ignored dependencies of path crates that are not members. That is why `en1995` passed.
- A manifest edited directly in the live tree passes no gate at all.
- Commit 782 changed 78 manifests and 26 locks (780: 88 and 185). The writer bridge's lock lags the `pixels-codecs` manifest changed in 782.
- At 07:25 today 166 locks got one inserted line (`semio-framework-tool-machine`, seen in two of them): one change was carried through, the older lag was not.

## Which locks matter
Every lock owner: the dependency sync runs `cargo fetch --locked` over them one after the other and stops at the first failure. The order is root, `✏️s`, then the plugin workspaces. `✏️s` is stale (67 findings), so the sync stops at the second lock and fetches nothing after it.

## `utf_types`
The lock is not wrong about it (`utf8_iter 1.1.0` depends on it). The crate is missing from `.cache/b/r/m/cargo/home`. The sync does not fetch it, because it fails on the stale `✏️s` lock first.

`✏️s` itself is one of the 30 locks the hub cannot resolve offline, so none of the stages refreshes it: until the step below has run, the sync keeps stopping there.

The 30 unresolvable locks need registry entries from crates.io, once, with the operator's permission. This writes only scratch copies, not live:

```bash
bun "<ticket>/fleet-native-lock-resolve.ts" <new scratch directory> <new report.jsonl> --online
```

It also resolves all the other locks again (about 25 minutes). After the locks are refreshed, `repo run workspace:deps-cargo` can fetch the archives.

## Stages (not landed)
1. `~/.local/share/semio/lock-dependents-stage`: the land gate refuses a manifest change that newly makes a dependent lock lag (message en/de names `repo stage lock`), and the check reports missing normal and build dependencies of non-member path crates. New test compares with Cargo itself. 7 lock tests pass; no type check, no land check, the gate was not run end to end. Land this first.
2. `~/.local/share/semio/lock-refresh-1-stage`: 20 locks (bridges first), each verified with `cargo update --locked --offline`; 16876 lines added, 9761 removed, no registry additions or upgrades.
3. Next groups, prepared only when they can land: from the repository root

```bash
bun "<ticket>/fleet-native-lock-stage.ts" <new stage directory> <new scratch directory> 20
```

About 8 groups. Before stage 1 lands, this finds only what the old check sees.

## Not covered
Direct live edits still bypass the gate. A check for that belongs in the lock keeper or a periodic lock check; not built.

## Update, 23 December 14:50
- The lock rule is live since 13:56. 187 locks are stale (188 at 14:45).
- `lock-refresh-1` was refused: 12 bases moved. At 12:05 the new crate `semio-os-flow-host-edits` was inserted into them (21 lines each), and two of those got a further change at 14:12 and 14:14. Those two are now current; the other 10 are still stale.
- New method: nothing in stock. `fleet-native-lock-stage.ts <stage> <scratch> 8 <stale list>` takes about 90 s for 8 workspaces, verifies each with `--locked` and takes the quietest locks first.

## Proposal: a lighter gate for lock-only stages
Today the `rust` gate runs `cargo check --keep-going --tests` for every member whose dependency set changed, in the member's own workspace.

Skip that build when all of this holds:
1. the changeset contains only `Cargo.lock` files;
2. per lock, every registry or git entry afterwards (name, version, source, checksum) was there before (removals are allowed);
3. per lock, every remaining registry or git package lists the same dependencies as before;
4. per lock, `cargo update --workspace --locked --offline` passes (resolution only, seconds).

Why nothing is missed: a lock only chooses versions. With no new or changed choice, the build is decided by the manifests and sources already on live, so a compile error would exist without this landing. The one case to keep building: a package name with two locked versions where a path crate gains an edge that either version satisfies; the rule should fall back to the build there.

Not implemented.
