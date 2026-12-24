# Which patches does a build from live still need? (2026-12-23, 08:45 to 09:00)

Compared: SEALED `~/.frz/bim`, LIVE `~/.frz/live-1223` (clone of about 08:33), and NOW, the live tree itself at 08:53. Every hunk was looked up by content in all three; open ones were read; `git apply --check` ran on scratch copies. **Nothing was compiled, type-checked or tested.** SEALED changed while I read it: 0d was applied there at 08:46.

`O` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `F` = `🧰️framework/🔨️modules`, `R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules`, `E` = `O/📺️renderer/🧑‍🎨engine/🧱️elements`, `NB` = `F/🏃️process/📦️artifacts/🏗️native-build`.

56 patch files: 11 are duplicates or superseded (last section), 45 were judged: 11 carry (one index entry without a patch comes on top), 32 drop, 1 optional, 1 not part of the build base.

## Order for a build from live

Take a new clone first (0b to 0d are half in NOW, not in LIVE), then:

1. `view-copy-1223.patch`
2. `host-input-group-label-empty-state-1223.patch` (before the underlays: the underlay patch is written on top of it)
3. `1223e/0b`, Rust files only: `git apply --include='*.rs'`
4. `host-input-kept-reopen-limit-live.patch`
5. `1223e/1-drawing-parsers`
6. `1223e/2-underlays` (one member line by hand)
7. locks: `U/3-locks-1223.patch` plus the missing entries, or regenerate
8. `tree-window-revealed-1223.patch`, with the one file `outliner/🖼️views/🦀️.rs` taken from `1223e/4`
9. `host-input-shell-notes-1223e.patch`
10. `host-input-copy-boot-example-1223e.patch` (four TypeScript files to rebase)
11. `secondary-presses-1222.patch` (test only)

`U` = the underlay ticket 26/12/22.

## Carry

| Patch | Purpose | State in LIVE | Work | Reason |
| --- | --- | --- | --- | --- |
| `view-copy-1223` | copy a view in one accounted step (tool key and edit speed) | absent, nothing equivalent | applies | the per-field cursors are unchanged in LIVE |
| `host-input-group-label-empty-state-1223` | utility group labels, empty states of plan, section, sheet, 3D | absent (12 framework, 13 BIM files). The React overlay `🈳️empty-state` that shows the states is already there | applies | without it the shell shows raw group ids and no start buttons |
| `1223e/0b-document-extent` | measure the document, warn from 75 %, never save what does not reopen | LIVE: absent. NOW: all TypeScript is in (in its 0d form), all Rust is missing | Rust applies to NOW (8 files); do not apply its TypeScript | the limit is still needed: see "Limits". `2-underlays` does not compile without the Rust part |
| `host-input-kept-reopen-limit-live` | native restore reads up to the archive maximum | absent, still 4 MiB | applies | the Rust line of 0d for live |
| `1223e/1-drawing-parsers` | DXF and PDF line readers | absent | applies (same file as the live variant in `U`) | feature |
| `1223e/2-underlays` | underlays | absent | after group-label only `🏢️model/Cargo.toml` fails: the neighbour line `👪️create-group` moved. Insert `🖇️create-underlay-file` as a member | take the frozen version, not `U/2-underlays-1223.patch`: that one applies but is older, lacks 14 files and the size check against 0b |
| `1223e/3-locks` | eight lock files | absent | only `🌎️hub/Cargo.lock` fails | `U/3-locks-1223.patch` applies but lacks entries of the newer underlay crates (4 lines each in the hub and model lock) |
| `tree-window-revealed-1223` | scroll to the selected tree row | absent; both fixtures of it are already in LIVE | applies alone; after the underlays one file fails, see step 8 | feature |
| `host-input-shell-notes-1223e` | history rows of the shell in batches | the module `E/🏛️ShellHost/📓️shell-notes` is in LIVE, nothing calls it | applies | only the wiring is missing |
| `host-input-copy-boot-example-1223e` | Save As, boot example, local documents | absent | rebase: `F/🧾️app-channel/🟦️.ts`, `…/🧳️archive-transfer/🟦️.ts`, `E/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts`, `…/🧷️handle-contract/🟦️.ts` | **conflict in meaning:** LIVE changed `read()` to `read(signal, progress)`, the patch makes the first argument `copyNonce`. Both are needed, for example `read({ signal, progress, copyNonce })`. Command tag 52 is still free in LIVE |
| `secondary-presses-1222` | test row for right presses | absent | applies | test only |
| schema index entry, no patch file | see "Changes without a patch" | missing | regenerate the index | |

## Optional

| Patch | Purpose | State in LIVE | Reason |
| --- | --- | --- | --- |
| `edit-result-1222` | the inverse of an edit travels once, not once per mutation | absent, never in SEALED either; applies | LIVE raised the result limit from 8 to 64 MiB, so the failure is further away, but the size still grows with the square of the rows. Rust and TypeScript must go in together; no Rust test exists |

## Drop: already in LIVE

All hunks are there; where a hunk differs, LIVE holds a later form of it.

| Patch | Purpose | Note |
| --- | --- | --- |
| `ack-fault-1222` | refusal text on the receipt | import texts reworded by `guidance` |
| `commit-compute-1222` | keep finished regions of a run that ends early | identical |
| `edit-port-1222` | one edit up to 1 MiB on the port | LIVE goes further: 64 MiB per edit (`F/📡️replication/🆔️ids`), still 262,144 per operation |
| `file-action-job-test-1222`, `file-actions-1222`, `hosted-file-actions-1222` | file actions, their test, hosted actor | test cases extended since |
| `guidance-1222-rebased` | EN/DE import texts | size text reworded |
| `host-input-1222` | modifiers and engagement in the 3D view | `plan_world3d_engagement_pointer` has a newer signature |
| `ifc-large-files-1222` | streamed IFC import | later form through `file-actions` |
| `mesh-resources-1222` | meshes in pages | later form in `O/🔌️plugin/🪟️window` |
| `open-window-1222` | open a window natively | context changed, line is there |
| `plan-ink-1222` | theme ink for plans | `canvas2d-layers/🦀️.rs` no longer exists in either tree; the paint code has a later form |
| `hub-lock-1222` | hub lock entries | in, see locks below |
| BIM only, same content in LIVE and SEALED: `bounded-edits`, `context-pick`, `edit-text`, `grouping`, `section-pick`, `shown-selection`, `text-edit-key`, `view-schema`, `view-schema-editor` (all 1222), `host-input-new-document-bim-empty-birth-1223` | | two or three windows of `shown-selection` are newer in LIVE |

## Drop: solved differently, replaced or obsolete

| Patch | Where LIVE solves it | Reason |
| --- | --- | --- |
| `1223e/0a-hub-batches` | `O/🏪️store/👷️worker/📮️hub-outbox` with `✂️batch-cut` (cut between edits), `🫥️payload-transfer` and `F/📡️replication/…/🫥️payload-reference` (large payloads travel by reference), `O/🏪️store/🔄️sync/📤️hub-outbox` | 8 files conflict and the limits it works around are gone. Two points stay open, see "Uncertain" |
| `1223e/0c`, `1223e/0d` | NOW holds their TypeScript (not in the 08:33 clone) | the only Rust line is `host-input-kept-reopen-limit-live` |
| `1223e/4`, `1223e/5`, `1223e/6` | the live variants in "Carry" | made for the older framework; they fail in 10, 5 and 6 files. Keep `1223e/4` for the one outliner file |
| `hub-lock-live`, `attempt70-root-lock` | | lock corrections for old states. `hub-lock.py` on LIVE now asks for one correction only: remove `semio-s-artifact-stdio-dwg-snapshot-objects` and `…-objects-entities` from one dependency list |

## Build tooling

| Patch | State in LIVE | Decision | Reason |
| --- | --- | --- | --- |
| `storage-gate-1223` | solved differently: the lane keeps its finished units in a file (`readRetainedAttemptV1`, `writeRetainedAttemptV1`), a component may reuse any idle lane of its owner (`share: "owner"`), passes delete outputs only when room is needed (`reclaimDemandV1`), stages book measured room (`stageHeadroomBytesV1`) | drop | 3 files conflict and both would keep a ledger. **Not covered by LIVE:** credit and lane still belong to one source snapshot, so a new capture starts cold. `lane-handover.sh` stays necessary |
| `sync-backlog-1222b` | absent; 2 files need a rebase (`⚙️engine/🦀️.rs` one hunk, `📮️publish/🦀️.rs` four) | not part of the BIM base | belongs to `g1-server` (`g1-server-1296`); it does not change what is built |
| patches inside notes: `storage-gate-1221.md`, `lease-gate-patience-1221.md`, `ledger-before-admission-1221.md` | in, partly in a later form | drop | |
| patch inside `launcher-memory-1221.md` (collect after each promotion) | absent, matches, also absent in SEALED | optional | only for the launcher's memory |

## Changes in SEALED without a patch

65 files under `🧰️framework` and `🌎️hub` hold content that no journal row names. 54 are explained by the patches above, line by line against the nearest published version. The other 11:

| File | What | Carry? |
| --- | --- | --- |
| `O/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🏙️bim.json` | has the entry for the mutation `copy-elements-to-storeys`. LIVE and NOW have the mutation but **not** the entry; it is the only BIM mutation missing there | **yes**, regenerate the index in live |
| `…/🧰️framework/🔨️modules/🔲️pixels.json` | an entry less | no |
| `E/🌐️World3dHost/🟦️.tsx` | old local mix of 22 December 11:40 | no, LIVE has all of it and more |
| `F/🖱️ui/🎨️styling/🔤️tokens` (3 files) | generated | no |
| `🌎️hub/Cargo.lock` | older lock with our corrections | no |
| `hub-outbox`, two sync actors, the React test config | patches on an older base | no |
| `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated` | generated; the playground list there is empty | no |

Ten framework files (tool run, store replay) are newer in SEALED than in LIVE. They are published versions that had not reached this machine when the clone was made; eight were still old in NOW at 08:53.

## Limits: what changed and what did not

| | SEALED | LIVE |
| --- | --- | --- |
| one edit, one batch | 1 MiB, payload 256 KiB | 64 MiB |
| one operation | 256 KiB | 256 KiB, larger payloads by reference |
| pending edits in the browser | 1 MiB, 64 messages | 128 MiB, still 64 messages |
| saved archive | 16 MiB | 80 MiB |
| one command into a program | 8 MiB | **8 MiB, unchanged** |
| member envelope | 256 KiB | 256 KiB |

Opening a document in the browser still sends the archive in one command. LIVE can therefore save up to 80 MiB but open only 8 MiB. That is why 0b to 0d stay; their limit is computed from the constants and rises by itself if the 8 MiB rise.

## What LIVE brings that our builds never had

- **App channel 27** (ours 26) and a new `run-job` event in `events.wit`. Guest and host must be rebuilt together. BIM's committed descriptor in live says 26, so the catalog withholds BIM until it is described again.
- **Automatic describe.** `dev playground` now describes withheld components of its variant itself before it boots (`O/🔌️plugin/📇️registry/🩹️readmission`). The first start for BIM is therefore a full component build.
- **The run owns its snapshot.** `dev playground` without `--source-cut` captures the sources, builds from the capture and serves the TypeScript from it (`SEMIO_OWNED_SOURCE_SNAPSHOT`, `O/🧑‍💻dev/🔌️vite-plugins/🧷️owned-source-vite-plugin`). Later edits show only after a restart; a notice names newer sources. This replaces much of what `planb` and `pin-snapshot.mjs` do.
- **Memory bookings.** The playground's parent process books 896 MB of its own. A cargo build starts with the least it needs and grows; peaks of check and link units are learned separately; the parent's wish is cut to what the host has.
- **Warden.** Releases a memory grant that its owner never took up (`🛡️warden/🕳️untaken-grant`).
- **Storage gate.** See "Build tooling". The component image is still 6 GiB (`componentBuildBytes`).
- **IFC catalog as data.** The generated IFC crates for entities, types, rules and functions are gone, replaced by a packed catalog. They were among the largest units of our builds (up to 3.6 GB each).

A clone built from LIVE compiles nearly everything again: about 2,350 framework files differ.

## Uncertain

1. **0a, taking back an edit.** If the browser has no room for an edit (64 unsent messages), LIVE tells the person but leaves the edit in the program. After a reload it is gone, and later edits may depend on it. 0a withdrew it. I found no replacement in `♻️artifact-lifecycle`. With 64 messages this is reachable offline.
2. **0a, replay after a reload.** LIVE replays all unsent edits in one message. That fails only above 64 MiB or 8,192 operations.
3. **LIVE's own sync is incomplete:** `O/🏪️store/👷️worker/🫥️payload-transfer/🟦️.ts` is imported and missing, also in NOW. The browser worker cannot load without it. Dropping 0a depends on its arrival. Other gaps: `gaps.md`.
4. `edit-result-1222`: whether a large result really passes in LIVE (64 MiB result, 8 MiB answer ceiling) was not traced.

## Not judged: duplicates and superseded files

`guidance-1222` (rebased file counts), `sync-backlog-1222` (b counts), `host-input-shell-notes-1223` and its snapshot (1223e counts), `host-input-group-label-empty-state-1223-snapshot-…`, `host-input-new-document-bim-empty-birth-1223-frz`, `host-input-shell-notes-1223e-frz` and `host-input-copy-boot-example-1223e-frz` (same as `1223e/5` and `/6`), `tree-window-revealed-1223-bim` (`1223e/4`), `hub-lock-web` (same as `hub-lock-1222`), `hub-lock-live-1222` (empty). Held: `decode-chunk-1223`, `retire-chunk-1223`.
