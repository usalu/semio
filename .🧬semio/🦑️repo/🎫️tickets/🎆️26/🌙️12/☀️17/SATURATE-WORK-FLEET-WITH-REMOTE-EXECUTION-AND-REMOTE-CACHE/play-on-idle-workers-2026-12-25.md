# Play release on idle workers, 25 December

Goal: remote execution and remote caching work, the play release is built on the idle workers, and the build lies in `~/Documents/play.semio-tech.com`.

## Why the workers idled

| Cause | Evidence | State |
| --- | --- | --- |
| Memory, not CPU: a 16 GB worker has 0.5 to 2.4 GB to give after floor (2457 MB), light lane (1024 MB) and reservations | `[capacity]` lines of m02: 5062 MB available, 520 MB spare | open; replica daemon and user apps hold most of it |
| A remote operation and its nested command book memory twice and wait for each other | run `20261225T202832025Z-30606-zr9zf7`, refused after 126 s, holder `fleet:action` | stage `nested-supplement-stage`, green, not landed, not tried in a real run |
| `--on any` gave up after "replica behind" or one infrastructure failure | run `20261225T202259661Z-15810-l25a4q` | stage `remote-momentary-turn-stage`, in the common landing |
| npm locks of four scopes lacked `nest-2d` and `nest-3d`; workers withheld graph, typecheck, test and run | `repo fleet why-not-ready` | fixed (peer session), proven by a frozen install |
| 28 `Cargo.lock` files were stale; release builds use `--locked` | m15: "cannot update the lock file" | refreshed with `repo cargo ... update --workspace --offline`, no external version moved, arrived on m02, m11, m18 |
| Changes reached the hub only in part, so the graph could not be read | 12 missing TS import targets, about 40 missing Rust targets | see below |
| Build agent of m08 crashed on an older landing policy | 417 crashes | fixed in `🚉️land/👷️remote-worker`, m08 serves |
| `stage-held` on m02, m07, m17, m22; sync off on m03, m06, m10 | `✋️holds/🔣️holds.json`, `deliberate` marks | left alone, user decision |

## Remote cache

- 40 of 107 recent fallbacks were cached results whose output blobs no longer existed. The scheduler now serves a stored result only when its blobs exist (`🗓️scheduler/🧾️cached-result`; 12 and 97 tests pass).
- 97 of 219 checkable declines were false matches of the mutation-derive detector in comments and strings (`🚀️offload/🗺️paths`; 19 tests pass). One neighbouring test (`nonregular.test.ts`) fails; its cause is in the unit-cache key, not in this change.
- Restores of whole tasks from the remote cache are not proven yet.

## Compiler partition on the hub

`.cache/b/r` was a stray folder that no setup could remove: the in-use probe believed reused process ids in days-old lock files, and `lsof +D` never finished within its 60 s. Fixed in `♻️retire/🔒️usage.ts` (12 tests). The doctor's `graph.image-missing (rust)` is a false alarm of the native reader: the store is the lane under `~/.l/3f08/x/p`.

## Half-arrived source changes

A replica can miss an edit on its own machine without any alarm. Found with `imports.ts` (34,175 files) and `rustmods.py` (56,865 files) in `🗑️generated/play-1225`.

- `ShellHost/🛬️natural-file-drop/⏳️opening`: original bytes from m07.
- DWG AC1018 viewer and editor: a deliberate move left the TypeScript twin behind; it now re-exports the AC1024 window as the Rust twin does.
- GIS (m07) and Energy (m15): being restored.
- Play publication: `PublishedPlayPagesV1` and the cohort digest were missing and were written anew. The original of m08 in `~/.local/share/semio/unpublished-edits-2026-12-20` has the same behaviour (digest returned, optional expected digest).

## Delivery

The release has four hosts: `play`, and `map`, `media`, `modules` below `assets.semio-tech.com`. All four belong to one generation. `place-play-release.py` in this folder verifies an export against its manifests and mirrors one family into its Pages checkout without touching `.git`.
