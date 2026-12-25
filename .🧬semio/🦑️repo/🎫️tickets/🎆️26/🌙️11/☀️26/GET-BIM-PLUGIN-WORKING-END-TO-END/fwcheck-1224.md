# 🧊️ Private copy for the 1224 framework check (prepared, nothing compiled)

## Copy

- `~/.frz/fwcheck-1224/src`: APFS clone of the live tree, taken 2026-12-24 08:38:13 – 08:39:06 (206521 files). Layout as `~/.frz/bim-1223e` (`fwcheck-1224-clone.py` reuses `frozen-build.py` without its store overrides and without its closure check, so `.frozen-ready` does **not** certify that check).
- Current state: **B** (A + batch + registry rows).
- State A is not a second clone. `~/.frz/fwcheck-1224/a/` and `b/` hold the files that differ; `python3 -I ~/.frz/fwcheck-1224/state.py use a|b` switches. Both directions were run once; B came back byte-identical.
- Disk: 24 GiB free after preparation. That is below the 50 GiB needed to keep the compile cache across restarts.

## Applied

Step A, verbatim (`patch -p1 --binary -E -F0`): `undo-clock-guest-live`, `undo-refusal-guest-live`.

Step B, in order. None of the batch had already landed in live.

| Patch | Applied as |
| --- | --- |
| `history-id-guard-1223` | **`-1224`** |
| `split-durable-group-1223` | original |
| `history-copy-1223` | **`-1224`** |
| `history-rescue-1223` | **`-1224`** |
| `history-rescue-rest-1223` | original |
| `large-coordinates-1223-framework` | original |
| `regions-origin-1223` | original |
| `large-coordinates-shared-1223` | original |
| `tree-reveal-framework-1223` | original |
| `load-failed-no-overwrite-1223-wgpu` | original |
| `load-failed-wgpu-notice-1223` | original |
| `load-generation-1223` | **`-1224`** |

### Why each `-1224` patch changed

The new patches sit beside the originals. They are cut against A plus the earlier batch patches, so apply them only in that order. The hand edits are in `~/.frz/fwcheck-1224/manual-*.py`.

- `history-id-guard-1223-1224`
  - `🎠️kernel/📜️history/🦀️.rs`: step A already adds a notice label, so the array goes 17→18, not 16→17.
  - `📡️replication` package `🦀️.rs` and `📡️spr/🦀️.rs`: live now also exports `MEMBER_PARTS_MAXIMUM`. It is kept and `MEMBER_PART_BYTES` is added.
  - `…/🎟️original/🧪️tests/🚫️rejection/🦀️.rs`: the context moved; the same two `use` lines are added.
  - `🗄️shell-uri-documents/🟦️.ts`: live's line gained other bindings; only `historyStore: core.historyStore` is added.
- `history-copy-1223-1224`: `🧭️input-funnel/🟦️.ts` import line. Live added a neighbouring import; the two action ids are removed from the live line.
- `history-rescue-1223-1224`: `📬️document-event-messages/🟦️.ts`. Live (load-failed React work) added `tellUnsaved` after `detach`; the `detachThenRescueV1` wrap is the same.
- `load-generation-1223-1224`
  - `🛂️admission/📄️document/🟦️.ts`: the constructor gained a clock parameter; the two fields are added after `#owed`.
  - `💾️saved-state/🟦️.ts`: live added `open-elsewhere`; `stale-load` is appended beside it.
  - `📬️document-observer/🟦️.ts` test: the fixture gained `persistenceBindings`; only the two `generation` lines change.

These four TypeScript files are not covered by a cargo check; run the TypeScript typecheck on them before landing.

## Registry rows and lock (copy only)

- `Cargo.toml` members: `…/🏪️store/⚙️engine/🧮️replay-census/📦️packages/🦀️rust` and `…/🏪️store/🧪️tests/📮️publication/📦️packages/🦀️rust`.
- `🧰️framework/Cargo.toml` members: the publication crate, as `registry-rows-1223.md` says. Both new crates declare the **root** workspace, and `os-store-engine` is already listed in both manifests the same way.
- `Cargo.lock`, `🧰️framework/Cargo.lock`, `✏️s/Cargo.lock`, `🌎️hub/Cargo.lock`: entries and dependency rows for `semio-os-store-engine`, the two new crates, `semio-framework-2d-booleans` and `-regions` (computed by `locks.py`, not by Cargo; other workspace locks are left to Cargo, so run without `--locked`).
- Not applied, because cargo check does not read them: the crate-boundaries fixture row, `📋️build-owners.json`, `🔒️dependencies.json`, taxonomy. They are still owed at landing.

## Commands

All package lists, smallest dependency closure first: `fwcheck-1224-packages.md`. Each stage runs `repo cargo --store=shared --configuration=prototype -- check …` inside the copy:

```sh
T=<this ticket folder>
sh "$T/fwcheck-1224-check.sh" a1     # set A changed crates (5), --all-targets
sh "$T/fwcheck-1224-check.sh" a2     # set A direct dependents (11)
sh "$T/fwcheck-1224-check.sh" b1     # set B changed crates (96), --all-targets
sh "$T/fwcheck-1224-check.sh" bwasm  # semio-os-store-sync-wasm on wasm32-unknown-unknown
sh "$T/fwcheck-1224-check.sh" b2     # set B direct dependents, framework + root workspaces (565)
sh "$T/fwcheck-1224-check.sh" b3     # set B direct dependents, BIM model workspace (259)
sh "$T/fwcheck-1224-check.sh" b4     # everything else: hub and other plugin workspaces (2823 -p in 219 runs)
```

The form of one command (framework-workspace crates carry `--manifest-path`, run from the copy root):

```sh
cd ~/.frz/fwcheck-1224/src && SEMIO_SOURCE_SNAPSHOT_MODE=off SEMIO_LANGUAGE=en \
  repo cargo --store=shared --configuration=prototype -- check --manifest-path "🧰️framework/Cargo.toml" --keep-going --all-targets -p semio-framework-geometry-vector …
```

Workspaces: `.` (root `Cargo.toml`), `🧰️framework`, and for test-only crates and dependents the plugin workspaces under `✏️s/…` and `🌎️hub`.

**Recommendation:** run a1, a2, b1, bwasm, b2 and b3. Leave b4: it repeats the same API use in the other plugins, at a cost this machine and disk cannot carry now.

## Limits

- Nothing was compiled, so nothing here says the batch builds.
- The dependents are every direct dependent of a changed library, whether or not its public API changed.
- Crate ownership comes from a `#[path]`/`mod` walk of the framework crates and those near the changed files, plus `semio-s-artifact-gis-gismap-gis2d` added by hand (its mirror module includes a changed panels test). `⚙️engine/📥️lifted/🏪️store/replay-census.rs` is behind the feature `replay-census`, which no manifest enables, so b1's root command turns on `semio-os-store-engine/replay-census`.
- `--all-targets` needs dev-dependencies, which Cargo resolves only for workspace members.
- Whether `🧰️framework/Cargo.toml` loads with members that declare the root workspace was not tested (that is live's state too). If a `--manifest-path` run refuses, drop the flag and check those packages from the root.
