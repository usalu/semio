# 🔒️ Lock repair, 25 December 2026 (hub g1-server)

Times are local (CET) unless marked UTC.

## ⚠️ Correction: `🌎️hub/bun.lock` was written during the freeze

The first version of this file said `🌎️hub` was unwritten. That was wrong. The first lock loop was suspended and killed, but it had already started `repo dependencies lock --scope 🌎️hub` at 21:29:16, when the `♻️mit-bestand` run ended (run `20261225T202916274Z-32539-p30hr7`, log created by the loop). The suspend did not hold; why is not known. The orphaned run ended at 21:37:59 with exit 0 and replaced the file after 21:35 (hash still `fd7e70a9…` at 21:35, `cc0460aa…` at 21:39), while the release build was reading the `🌎️hub` snapshot. The process was not checked after the kill. `🏢️semio-tech` was not started by that loop.

## Result of the first round (as seen at 21:35)

- `✏️s/bun.lock` and `♻️mit-bestand/bun.lock` were relocked, pass a frozen install and are on g1-m07, m11, m15 and m21.
- All four workers answered `repo fleet why-not-ready`: "reports setup ready and is registered with the scheduler" (m07, m15, m21 at 21:34, m11 at 21:35).
- `🌎️hub` and `🏢️semio-tech` are **still stale** and were left unwritten (a release build is reading their snapshot).

## Cause

The members `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/{◻️2d,🧊️3d}/📦️packages/🟦️typescript` (files dated 25 Dec 08:17, listed in the scope `package.json` files) were added without a relock. The hub's locks did not list them either, so this was **not** a replication problem: before the repair m07, m11, m15 and m21 held the same `✏️s/bun.lock` as the hub (`f77496a2…`).

Four scopes were stale for the same two members: `✏️s`, `♻️mit-bestand`, `🌎️hub`, `🏢️semio-tech`. Root and `🎓️teaching` pass the lock comparison. `🧰️framework` is no dependency scope (no lock, no `package.json`). The `repo doctor --only=dependencies` warnings (generation older than inputs) are not the same thing as a stale lock.

## Lock diffs (parsed comparison, not line diff)

| Scope | Packages added | Removed | Version changed | Workspace entries added |
|---|---|---|---|---|
| `✏️s` | `@semio-tech/nest-2d`, `@semio-tech/nest-3d` (workspace) | none | none | the two nest members (0.1.0) |
| `♻️mit-bestand` | the same two | none | none | the same two, as `../✏️s/…` |

In the `✏️s` text diff two framework workspace blocks (time-travel rs, actor ts) also change position; their content is equal.

## Hashes (sha256, first 16)

| File | Hub before | Hub now | m07 | m11 | m15 | m21 |
|---|---|---|---|---|---|---|
| `✏️s/bun.lock` | `f77496a25b309288` | `106cdbec7d719c0d` | same as now | same | same | same |
| `♻️mit-bestand/bun.lock` | `a9f118c412fabb7a` | `e3cb723331d636f7` | same as now | same | same | same |
| `🌎️hub/bun.lock` | `fd7e70a9224b4b6b` | unchanged | not read | | | |
| `🏢️semio-tech/bun.lock` | `92c4596d453d0522` | unchanged | not read | | | |

Worker reads: `repo fleet mesh call <worker> read --input='{"paths":[…]}' --json`, at 21:33. m07 had the old `♻️mit-bestand` lock at 21:30 and the new one at 21:33. The hub's replication delivered both files although its sync was reported off.

## Commands

| Command | Exit |
|---|---|
| `repo doctor --only=dependencies --language=en` | 0 (6 warnings) |
| `repo preflight --language=en` (before) | 1: four scopes stale |
| `repo dependencies lock --scope ✏️s --language=en` (done 21:15) | 0 |
| `repo dependencies lock --scope ♻️mit-bestand --language=en` (done 21:29) | 0 |
| `repo preflight --language=en` (after) | 1: only `🌎️hub` and `🏢️semio-tech` refused |
| Bun 1.4.2 `install --frozen-lockfile --lockfile-only --ignore-scripts`, new `✏️s` lock | 0, lock unchanged |
| same, old `✏️s` lock (negative control) | 1, "lockfile had changes, but lockfile is frozen" |
| same, new `♻️mit-bestand` lock | 0, lock unchanged |
| same, old `♻️mit-bestand` lock (negative control) | 1, same message |

The Bun runs used `repo tools exec --cwd=<copy> --light bun -- install …` on a copy of each scope (scope `package.json`, lock, member `package.json` files) outside the repository.

Each lock run took about 5 to 10 minutes. The `♻️mit-bestand` run was admitted at once for capacity, waited 48 s for the dependency build lease, and spent the rest staging, replaying and walking ownership in the dependency store.

The first lock loop covered all four scopes. It was suspended and then killed to stop it before `🌎️hub`; this did not work (see the correction above).

## Blockers

| Id | Scope | Last seen (UTC) | State |
|---|---|---|---|
| `g1-m11-845` | `✏️s` | 25 Dec 20:04 | cause fixed; workers ready |
| `g1-m07-654` | `♻️mit-bestand` | 25 Dec 19:57 | cause fixed; workers ready |
| `g1-m07-656` | `♻️mit-bestand` | 25 Dec 08:21 | cause fixed; workers ready |

None was resolved here. The recorded text of `-654` and `-656` (first seen 24 Dec) says the reverse, "is listed by the lock but is no member": an earlier mismatch in which lock and manifest had changed in the other order.

## `rust` partition image

Handed to another session by the coordinator; nothing was changed. Seen before the handover: `.cache/b/r` has `m`, `s`, `shards.jsonl` but no `fixed.dir`, `fixed.dmg` or `image.json`, and files under `m` were still being written at 21:21. This matches "Anchor-less `.cache/b/r`" in `darwin-lane-adoption.md` (the Rust launcher falls back to a plain `.cache/b/r/m`); that it has the same origin now is an inference.

## Not verified

- `repo dependencies ensure` / `sync` was not run: they write `node_modules` links inside member packages under `✏️s` and `🧰️framework/🔨️modules`, which the release build is reading, and `ensure` also covers the two stale scopes. So no real installation with the new locks was done on the hub.
- No worker was observed running a graph, typecheck, test or run task; readiness is what `why-not-ready` reports.
- g1-m07 does not yet hold the new `🏢️semio-tech` and `🌎️hub` locks. Which version of `🌎️hub/bun.lock` the release build's snapshot read was not checked.
- The locks are modified in the working tree, not committed.

## Second round: freeze lifted for `🏢️semio-tech` and `🌎️hub`

| Command | Exit |
|---|---|
| `repo dependencies lock --scope 🏢️semio-tech --language=en` (21:39 to 21:49, written 21:47) | 0 |
| `repo dependencies lock --scope 🌎️hub --language=en` (21:49 to 21:57, rewrote identical bytes) | 0 |
| frozen install, new `🏢️semio-tech` lock / old lock `92c4596d…` | 0 / 1 |
| frozen install, new `🌎️hub` lock / copy taken at 21:39 (already `cc0460aa…`) | 0 / 0 |
| frozen install, `HEAD` `🌎️hub` lock `fd7e70a9…` (the real negative control) | 1 |
| `repo preflight --language=en` | 0: no lock refused (2 unrelated build graph warnings on gismap) |

Both diffs (parsed comparison; `🌎️hub` against `HEAD`): only `@semio-tech/nest-2d` and `@semio-tech/nest-3d` added as workspace entries and packages; nothing removed, no version changed. Each run waited about 34 s for the dependency build lease and then got it; no wait on the `repo tools setup all` of the other session was seen.

| File | Before | Now | m02, m11, m21 (22:01) | m07 (22:07) |
|---|---|---|---|---|
| `✏️s/bun.lock` | `f77496a2…` | `106cdbec…` | current | current (22:01) |
| `♻️mit-bestand/bun.lock` | `a9f118c4…` | `e3cb7233…` | current | current (22:01) |
| `🏢️semio-tech/bun.lock` | `92c4596d…` | `3714fb12…` | current | **old** |
| `🌎️hub/bun.lock` | `fd7e70a9…` | `cc0460aa…` | current | **old** |

g1-m07 has not received the last two files, and `repo fleet why-not-ready m07` answered "refused by the launcher check (stage-held)" at 22:07 (it was ready at 21:34). The cause of the delay was not investigated; `stage-held` may be the bounded lock hold described in `worker-dependencies-lock-drift.md`, which is an inference.
