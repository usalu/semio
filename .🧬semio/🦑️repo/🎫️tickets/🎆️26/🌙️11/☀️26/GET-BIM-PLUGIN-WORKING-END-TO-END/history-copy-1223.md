# History-free copy and rescue (2026-12-23)

Patches, in apply order:

| Tree | Order |
| --- | --- |
| live | `history-id-guard-1223.patch` → `split-durable-group-1223.patch` → `history-copy-1223.patch` (31 files) |
| `~/.frz/bim-1223e` | `history-id-guard-1223-frz.patch` → `history-copy-1223-frz.patch` (33 files) |

Both copy patches are **regenerated on top of the current guard patches** (21:40) and do not apply without them; the live one also needs the split. The one failed hunk of the earlier live patch (`🪆️children/…/🧵️instance-root`) came from live drift around `holds_work`, not from the guard.

**State: written by reading. No Rust compiled or run, no TypeScript type check.** What ran, on scratch copies: each stack applied with `patch -F0` without a failed hunk; `rustfmt` parse of the changed Rust files; TypeScript `transpileModule` of the changed TS files; JSON parse; the TypeScript twin 6/6 (Node with a `bun:test` shim); source closure sizes with `readRustSourceClosureV1`. Nothing was written into either tree.

## 1. What today's way out loses (BIM)

`B` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. All carriers lose history, undo, checkpoints and the document identity, except the archive, which keeps all of it including the identity count.

| Carrier | Model content | Offered to the user | Source |
| --- | --- | --- | --- |
| **JSON (whole model)** | **lossless** (`IoFidelity::Exact`, the whole `ModelSnapshot`) | Export Model; read back by `importModel` | `B/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧾️json/…/🦀️.rs:24`, `B/✏️editor/🎮️commands/📤️export-model/🦀️.rs:35` |
| DSL text `.bim`, binary pack | whole record; no skipped field in the schema | not in Export Model | `B/🚪️io/📝️text/📸️snapshot/🦀️.rs:18-31` |
| SQLite snapshot | every one of the 66 snapshot fields is named in the codec (name search, not a round-trip run) | codec only | `B/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` |
| IFC 2x3 / 4 / 4.3 (also the natural file Save) | **lossy** | yes | export `…/🏗️ifc/…:10` Lossy, import Semantic |
| gbXML, energy, GLB, SVG, DXF, DWG, CSV, XLSX, BCF, PDF sheets | derived, lossy | yes | `…/📤️export/🧵️serializers` |
| Document archive | genesis + history | Export / Import Document | resets nothing |

IFC, by a field-name search over the leaf code (not a round trip):
- not written: sheets, viewports, sheet revisions, clash sets, rules, issues, issue comments, schedules, component overrides;
- not read back: the same, plus structural supports, load cases and loads;
- carried: views with their annotations, families and components, design options and worksets (`…/🏗️ifc/🧭️options/🦀️.rs:21`).

BIM's schema has no underlay field. Per-user window and view state is in no carrier.

**Today's lossless way:** Export Model → JSON, New document, `importModel` with that file. Two cautions, neither tested: `importModel` replaces the open document (so make a new one first), and the file text travels as a command argument, so a large model may hit the 8 MiB command limit although the action allows 64 MiB.

## 2. Save Copy Without History (built)

Footer and command palette of every app, beside Export/Import Document: "Save Copy Without History" / "Kopie ohne Verlauf speichern". It downloads a `.semio-archive` named `…-without-history`; the open document is untouched. Import Document opens it.

- The guest answers `ReadState {part: "historyFreeCopy", documentId}` with the archive bytes: current snapshot as the pack, an empty log stamped with a new identity (`crypto.randomUUID()`), dialect set, owner dropped. **No wire change and no channel version bump.** Guests must be rebuilt.
- Owned members keep their identity and content, lose their history and are rebound to the new parent identity.
- Store functions: `history_free_pair`, `history_free_member_pack` (`🏪️store/🚪️io/📝️text/🧼️history-free`).
- Task row with Cancel. Progress is open-ended: the guest encodes in one turn, like today's Export Document. Cancel stops waiting; it cannot stop the turn.
- **One reply.** The guest answers in one `ReadState` page. Above 8,388,576 B (host answer ceiling less 32 B) it answers `{"tooLarge":{bytes,maximumBytes}}` instead of the archive; the shell says in EN/DE that nothing was saved, the size, the limit and the way out (export the content in its file format), before anything is written. The member limit (256 KiB) is still checked in the shell. Law at limit and limit + 1: Rust and TS, `🧫️fixtures/🧫️history-free` (`replyMaximumBytes`, `refusal`).
- **wgpu shell.** It performs none of the three document archive verbs, so it now lists none: Export Document, Import Document and Save Copy Without History are dropped in `resolve_commands` (palette, command panel, menu bar, search). Export/Import Document were listed there without being performed before this patch. Law: `🐚️Shell/🧪️tests/🔬️wgpu-command-registry`.
- Not available: hub documents held by a browser actor (refused with a notice); refused during a history edit.

## 3. Rescue

### The premise is false
The archive does **not** hold the current content. Its parent pack is the **genesis** snapshot (`📦️document-spr-pack-and-history-composition/🦀️.rs:402`), and the browser saves without a history head (`🧵️instance-root/🦀️.rs:25`). Current content exists only as genesis + replay. (A head, where a native or hub save wrote one, holds a snapshot, but it may be missing or stale.)

### What works instead
Replay needs no causal set: `parse_document_pack` replays without the 8,192 limit; only building the store seeds it. So the content is computed by replaying, then handed out as a history-free pair.

### Built (memberless documents, so BIM)
Import Document: the load is refused → the shell asks the same fresh instance for `historyRescue {documentId, pack, spr}` → the guest replays, counts identities, and answers only if they exceed `MUTATION_DAG_CAPACITY` → the shell loads the answer into that instance and says in EN/DE that the history was too long and the file is unchanged. Any other refusal shows today's "could not be opened". The picked file is only read.

### Limits, all open
| Limit | Why | Way on |
| --- | --- | --- |
| only the picked-file Import Document | other open paths have their own publish steps | call the same query from the kept-document, folder and hub opens; a folder document must get a new identity and must not be written back |
| pack + history up to about 6 MiB | base64 inside one 8 MiB command | rescue inside the paged load (`large-documents-1223.md`), or a staged upload |
| one guest turn, no progress | `parse_document_pack` is not stepped | `parse_decoded_document_spr_observed` already reports progress and breaks; give it a job |
| may exceed the guest's turn budget for big histories | not measured | **first thing to check when compiled** |
| documents with members | members need their own types to replay | replay per member in the same job |
| wgpu shell, MCP | TypeScript shell only; the wgpu shell no longer lists the three verbs; MCP not looked at | port the verbs to the wgpu shell-actions and archive transfer (`📤️archive.rs`, `📦️archive.rs` exist there with no caller) |

A kept document that is over the limit and reachable through no file (browser local catalog) is **not** rescued by this patch.

## Tests
| Law | Where |
| --- | --- |
| synthetic pairs of 3, 8,192 and 8,193 edits: only the last is rescued; content equals; copy has a new identity and no edit or transition; input bytes unchanged | `🏪️store/🧪️tests/🧼️history-free/🦀️.rs` (live: mounted in `semio-os-store-publication-tests`; frz: in the durable-group companion) |
| query shape, `pk:` base64 against Node, file name, cancel | `…/🧼️history-free/🟦️.ts` + `🧫️fixtures/🧫️history-free` |
| the new verb runs exactly its transfer | `🏛️ShellHost/📨️program-invocation/🧪️tests` |

Missing: a guest law for `historyFreeCopy` with members and for `historyRescue` through a real instance; a shell test of the import fallback.

```
# live
repo cargo --lang=en --store=shared --configuration=prototype -- test --locked -p semio-os-store-publication-tests history_free
# frz
repo cargo --lang=en --store=shared --configuration=prototype -- test --locked -p semio-os-store-durable-group-tests history_free
```

## Split of `semio-os-store-durable-group-tests` (live only)

By subject: the durable-group journal, recovery and graph-group laws stay; announcement, published reload and deferred replay (and the copy's laws) move to the new `semio-os-store-publication-tests` (`🏪️store/🧪️tests/📮️publication`). Three `fixture_text!` paths follow the new manifest directory. Registry rows: `registry-rows-1223.md`.

| Crate | Bytes (limit 262,144) | Files | Active lines | Tests |
| --- | --- | --- | --- | --- |
| durable-group, before | 264,846 | 13 | 3,268 | 58 |
| durable-group, after | 188,119 | 9 | 2,203 | 42 |
| publication, split only | 78,346 | 5 | 1,091 | 16 |
| publication, with the copy | 83,659 | 7 | 1,164 | 19 |
| frz durable-group, with the copy (no split needed) | 240,553 | 12 | 2,938 | 52 |

Names before and after (`split-durable-group-1223-names.md`): 58 = 42 + 16, none lost or doubled. All 27 laws that `document-checks` and the GIS assembly check list by name stay in the durable-group crate. Dependencies of the new manifest were chosen by name search plus every entry with a feature; **not compiled**, so expect to add or remove some.

## Look at first when compiling
1. `history_free_archive` in the children `instance-root`: member types (`document_pack_bytes`, `owner`).
2. The Rust law builds `HistoryEdit`s by hand; replay validation may want more metadata.
3. Lists that pin the framework's commands may now drift (for example `🔌️plugin/🖥️host/🧪️testing/🧩️component/🔣️.json`, MCP `natural-file-ports.json`).

## Guard wording with the copy (applied to both guard patches)

The guard patches carry these texts.

`history.full` and `history.gesture-stopped` (Rust and TS tables, the two notice fixtures, the list-notices expectation): replace that sentence, up to "… starts without the history.", with

- EN: "Where “Save Copy Without History” is listed, run it and open the copy with “Import Document…”. Where it is not listed, if this editor can save the content as a file and open it again, do that while this document is open. The new document starts without the history."
- DE: "Wo „Kopie ohne Verlauf speichern“ angeboten wird, führen Sie den Befehl aus und öffnen die Kopie mit „Dokument importieren…“. Wo er fehlt und dieser Editor den Inhalt als Datei speichern und wieder öffnen kann, tun Sie das, solange dieses Dokument geöffnet ist. Das neue Dokument beginnt ohne den Verlauf."

`DOCUMENT_FILLING_WAY_LABEL_V1.other` (TypeScript shell only, so the command is always listed):

- EN: "To go on past the limit, run “Save Copy Without History” and open the copy with “Import Document…”; the history stays behind."
- DE: "Um über die Grenze hinaus weiterzuarbeiten, führen Sie „Kopie ohne Verlauf speichern“ aus und öffnen die Kopie mit „Dokument importieren…“; der Verlauf bleibt zurück."

Caveats: hub documents held by a browser actor refuse the copy. Whether BIM's Export Model and `importModel` round trip works in the wgpu shell is not verified.

## Composition
- With the refuse-before-apply stage (`scratchpad/ids`): one shared file, the durable-group companion; the mounts are in different places and both apply. After theirs lands, replace the inline identity count in `rescued_history_free_pair` with their `edit_causal_identities`.
- The frozen variant differs: no retry on the copy's notice, string-typed `read_state` returns early, and it adds `readSnapshotPack` to the app channel client.
