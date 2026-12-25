# Long-session trap (2026-12-24)

Short names as in `brief.md`; `PL` = `OS/🔌️plugin`. Marks: **[read]** seen in the code, **[assumed]**. Nothing compiled or run by me.

## Cause [read]

| Step | Where |
|---|---|
| Every captured command context takes one snapshot read lease on the draft store and one on the transient store | `ArtifactOwnedToolJobContext::with_source_issuers` |
| A returned lease keeps its slot until a pump retires it. A registry has 1,024 slots | `SNAPSHOT_READ_LEASE_CAPACITY` |
| The transient store is pumped only when the app supplies a transient root retirement factory. The trait default was `None`, and CAD (`Transient = NoTransient`) supplies none | `📄️docs/🦠️envelope/…/🚪️ingress` stage 3; app, editor and viewer traits |
| So CAD never frees a transient slot. After about 1,024 contexts (about 8 per box, hence about 120 boxes) `current_read` is refused | |
| The context root stays unbound, the command is refused, and retiring that context failed with "context projection retains no matching original Store issuer", which traps | `OS/🏪️store/🔗️read/🪞️projection` |

Every app that declares no transient factory is affected, not only CAD.

## Fix (live tree and `~/.sbc/s`)

1. The three trait defaults return `shared_transient_local_root_retirement_factory` (`PL/🫧️transient/♻️retirement`), so the transient reads are pumped.
2. The transient issuer now has pressure and headroom like the others: the pump runs ahead of its rotation, and a command waits for it instead of being refused. Typed mounting gates the draft and transient issuers as well.
3. An unbound context root retires normally (it is only a shared pointer), so a refused capture refuses that one command and never traps.

The apply script is `ls.py <tree root>` in the session scratchpad.

## Proof: pending

`a_session_takes_two_thousand_commits_with_undo_and_redo` (CAD `🔌️backbone-commits`, ignored by default): 2,000 `addObject` commits with undo, and redo every tenth; prints time per commit and resident memory each 100; asserts the last block takes at most twice the second. Asked `a61a4575d9650d7e2` to run it without and then with the fix (a clone of its path-bound target would not fit the disk).

- Not yet run. The repro and the fix are both unconfirmed by execution.
- 500 commits in the browser: not done; it needs a guest built with the fix.
- Not examined: whether window-transient, window-config and presence issuers keep up over 2,000 commits. The test will show it.
- The document history grows with every commit by design, so resident memory is expected to rise linearly; the numbers will tell whether it is more than that.

## What the user loses when a plugin stops [read, not reproduced]

- A guest that dies with a live instance is restarted automatically (`🚑️guest-recovery`): new instance, then the document from the archive the shell holds or from its folder or hub, up to a crash limit.
- "This plugin stopped" with **Restart plugin** appears for an actor that died with **no** instance (`dead-actor.ts`). Its button then finds nothing live (`createActorTrapRegistryV1.restart` answers false) and falls back to `reloadPlugin`, which retires the program. The pending recovery of the document is not retried on that route. This is a plausible cause of the restart that did not recover (`io.md`), **not proven**, and **not fixed**.
- The trap above happened again on the recovered instance only after another 1,000 contexts, so a restart itself was not the fault there [assumed].

## 512 objects in one commit (2026-12-24, not yet compiled)

Bounds [read]: `PRIVATE_CHILD_GROUP_MAXIMUM_CHILDREN = 64` (200 parts are 201 members, the reported refusal); `CHILD_RESTORE_MAXIMUM_REFERENCES = 64` declared children per document (would break following and reopening above 64); the 64-slot child-content retirement ring (group undo asked for one slot per child in the document, apply and follow one per member).

Changes (live and `~/.sbc/s`; apply script `big.py <root>` in the scratchpad):
- `🧰️framework/🔨️modules/🧬️schema/🧩️composition/📥️admission/🦀️.rs`: 1,024 references, 4,096 visit steps, borrowed projection rows on the heap instead of a 64-entry inline array.
- plugin `🧩️composition/📬️publication/🤝️group/📦️owner` (1,024 children) and `🪟️mounted/📚️members` (receipts follow it).
- plugin `🧵️instance`: `publish_members_content` publishes any number of moved members as one generation (group history ×2, member folding); follow reclaims at most one ring.
- CAD `🧭️transform`: a derived step above 512 solids, or above 1,000 topologies in the document, is refused before anything changes (`cad.too-many-objects`, EN/DE).

Wire: one transition per member, parts of at most 196,608 bytes, batches cut at 262,144; 513 envelopes are below the browser's 4,096 per turn [read].

Open: nothing run; the work quote of a child projection grew about tenfold (stall risk); a refused group publication still returns a plugin fault and has not been turned into a plain refusal (CAD can no longer reach it); delete of 512 and arrays not traced separately.

## Undo refused after DXF import (`child-root-retirement-span`)

Cause [read]: not the size of an object. Group undo asked for one retirement slot per member of the whole document and refused above 64. Undone imports keep their members registered, and that browser session had imported STEP, IFC, GLB, OBJ and DWG before DXF (36 + 15 objects by then), so DXF was only the import that crossed 64.

Fix (live and `~/.sbc/s`): group undo and redo publish all moved members as one generation (section above), and `admit_child_content_publication_span` never asks for more than the ring holds, which covers checkpoint and checkout over many members too. Not compiled.

Law cases asked of `a61a4575d9650d7e2`: more than 64 accumulated members then undo and redo; one child of 50,000 triangles; 15 children of 5,000; each with reopen. The size cases are not the suspected cause but check it.

## Saved but not readable again (acbf Round 7)

acbf's claim, checked [read]: the 200-box reload failed in `📡️spr/📜️history/🛬️decode/🧵️edit`, where the older copy bounded the operations of one edit by `maximum_fields` (128). Live and `~/.sbc/s` now use `ProtocolLimits::max_op_count_per_edit` (100,000), the writer's own bound, so 512 and 1,000 operations pass both ways. It was **not** enough alone:

| Pair (write bound / read bound) | State |
|---|---|
| operations per edit: 100,000 / 128 | fixed before |
| ids of an undo, redo or checkpoint transition, supersede inputs, pins, authors: unbounded / 128 (undoing a 200-operation edit would have made the history unreadable) | fixed now, 100,000 |
| dependencies per operation and per transition, messages per edit: unbounded / 128 | fixed now, 100,000 |
| stdio member history: edit frame and one binary value 1 MiB, 8,192 records, 8 MiB allocation / unbounded (a large mesh or a long session on one child) | fixed now, the archive's ceilings (`SEMIO_MEMBER_HISTORY_LIMITS`) |
| conflicts per history: unbounded / 128 | open |
| gis, layout and puzzle declare their own member limits (gis frame 1 MiB) | open |
| tool-run history limits (frame and binary 1 MiB, 8,192 records) | open, not traced to a saved file |
| operation shared with peers: 262,144 bytes; larger stays on the device | by design, member parts stay below it |

Not done: there is no single source for these limits yet (`HistoryReadLimits` is declared in several places), and a commit that could not be read back is not refused before it is applied. Changed files: the history decoders `message`, `metadata`, `transition`, `transition/payload`; stdio `semio … ✉️base/🦀️.rs` (live and `~/.sbct/s`; not `~/.sbc/s`). Existing decoder laws that expect a refusal above `maximum_fields` will need their expectation updated. Nothing compiled.

## JSON (model space) import traps

Not fixed. The message is the 32-bit overflow of the accumulated `copied_bytes` in `RetainedCloneProgress` (`🌱️value/🎟️control/🧬️contract/📏️physical`), so something copies the same data again in every turn; which clone does that I have not found, and a 64-bit native run will not overflow (it will show as an enormous `copied_bytes`).

## Safety net, one source, instrumentation (written, not compiled; live and `~/.sbct/s`)

- **Safety net.** Refused before anything changes, with an EN/DE message: a commit (typed publication and group member) with more operations than one edit may hold, and a locally authored undo, redo, checkpoint or supersede naming more items or dependencies than that. These are count checks only. Byte size of the whole saved document (80 MiB) is **not** checked before a commit, and import has no extra check beyond the CAD object caps.
- **One source.** `HistoryReadLimits::DOCUMENT`, `HISTORY_DOCUMENT_BYTES`, `HISTORY_MAXIMUM_LIST_ITEMS` in replication `⚙️codec/🎟️history-limits`; used by the document archive loader, stdio, gis, layout and puzzle member declarations; conflicts now use the list bound. Not yet moved: the writer side still reads `ProtocolLimits` (same number), the archive schema has its own `DOCUMENT_ARCHIVE_MAXIMUM_BYTES`, tool-run and window-config limits keep their own values, and there is **no TypeScript twin** (I found no TypeScript reader with these limits). The law only checks the constants against each other.
- **JSON trap.** `StepLedger::retained_byte_sites_text()` lists copied bytes per consuming call site in debug builds; run asked of `a61a4575d9650d7e2`.

### Recovery: what the user gets when a saved history is refused
From the loader's shape [read, not traced end to end]: **nothing of it**. `document archive parent SPR was rejected` fails the whole load; there is no prefix load and no notice pointing at a backup. acbf saw the 15-object document because that was the boot document, not a recovered prefix. This does not meet the requirement and is **not implemented**: it needs the history decoder to stop at the first refused record, keep what it has, and the shell to say so and keep the original bytes.

## Recovery: the salvage core (written, not compiled, **not wired into loading**)

`OS/🏪️store/🚪️io/📝️text/🩹️salvage`: `salvage_history` finds the longest prefix of a saved history that reads and counts the later steps; `salvage_document_archive` returns the declared result for the page: `original` (untouched bytes for "Download backup" and the "damaged original" entry), `opens` (what "Continue with this state" loads, `None` when nothing reads), `unread_steps` (`None` when the damage hides the number), `damaged_members` (artifact ids). It writes nothing. Sweep law: cut at every length and flip every byte of a five-step history; loss is never silent.

Found on the way [read]: `decode_history` keeps only what precedes the last readable commit record and drops the rest without a word, so a damaged tail is lost silently today.

Not done:
- **The loader does not call it.** The archive load is a staged job in `🔌️plugin/🗃️document/🗄️document-archive-load`; it has to run the salvage on refusal, load `opens`, and hand the result to the page. Until then a refused history still opens as nothing.
- No "damaged original" second entry is written (that belongs to the store that holds the file), no page work (`a6d026a51b2c2ca5f`), no names instead of ids for damaged members, and member readability is a predicate the loader still has to supply.
- Parent and children are **not** verified consistent: a member saved newer than a cut parent is kept as it is.
- Only the parent history is prefix-recovered; a damaged member is left out whole.
- Cases not covered by the law: over-limit edit, missing child, child newer than parent.
- The 80 MiB total check before a commit and the import pre-check are not started.

## Member envelope bound (2026-12-25): `next-guest/03-member-envelope.patch`

Against `~/.sbc/s` (dry run applies; not compiled, not run). Independent of the earlier reader-limit, safety-net, salvage and one-source files.

- New `ARTIFACT_MEMBER_ENVELOPE_MAXIMUM_BYTES` = 64 MiB, used by archive load admission, member drive, member close release and hydration fold grants. `ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES` stays: it also sizes JSON page ingress (4,096 pages = 16 MiB at most, page slots reserved up front; puzzle derives from it).
- Semio member history: frame and binary 64 MiB, records 1,000,000, allocation 128 MiB.
- All are ceilings; on these paths buffers follow the real length [read at the changed sites; the member factory's own allocations were not traced, and a 20 MB member on wasm is untested].
- **Not in the patch:** the check before a commit (a member's encoded size is not known before it is encoded; any cheap estimate needs new state), and the laws (asked of `a61a4575d9650d7e2`).

### Every other bound on one member, at about 1 KB per simple box [sizes estimated]
| Bound in the current guest | Bites at about | After this patch |
|---|---|---|
| member envelope 262,144 B | 250 boxes (213 opens, 312 refused) | 64 MiB, ~60,000 |
| history: one edit frame 1 MiB | 1,000 boxes in one commit | 64 MiB |
| history: allocation 8 MiB | a few thousand boxes | 128 MiB |
| history: 8,192 records | 8,192 single-box commits | 1,000,000 |
| history: file 64 MiB | ~50,000 | unchanged |
| **reading lists of more than 128** (undo or redo of one commit, dependencies, messages) | **undoing a 129-box commit, then reload** | unchanged: needs reader limits part 2 |
| archive as a whole 80 MiB; 1,024 members | ~70,000 boxes | unchanged |
| way back after import or example switch 16 MiB | ~15,000 boxes (switch then has no undo, with a notice) | unchanged |
| snapshot half (131,072 B) | not checked for CAD (only process3d reads it) | unchanged |
| CAD: 1,000 solids with own topology per document | 1,000 solids | unchanged |

Blob limits were not examined.

### `04-member-open-records.patch` (on top of 03)
`a61a4575d9650d7e2` ran the 150-box law with 03: `owned member 0 was rejected by its typed open (Capacity)`. Caused by 03 [read]: the member opener takes its dictionary limits from the history limits and refuses more than 8,192 records, so 1,000,000 refused every semio member. It also verifies the member history with a 1 MiB frame default. 04 takes up to 1,000,000 records, keeps the dictionary index at 8,192 entries and verifies with a 64 MiB frame. Not compiled. Still bounded after it: 8,192 dictionary strings and 1 MiB of them per member history (at how many boxes that bites is not known).

### `05-member-dictionary.patch` (on 03 + 04; dry run applies, not compiled)

Member history dictionary: 8,192 → 131,072 entries and 1 MiB → 16 MiB, in the dictionary defaults and check, the delta record reader, the index (128 → 2,048 pages of 64, allocated as filled), the id reference reader and the opener. The writer (`DictBuilder`) has no bound; I found no TypeScript reader of member dictionaries.

**Strings per edit: not measured** (I did not find the saved sessions). From the encoder [read]: an id ending in `-<lowercase uuid>` adds only its prefix, once; every other id is a new string, including `<edit id>#<position>` and `transition-<16 hex>`. So the estimate is 1 to 4 new strings per edit, one or more per undo or redo, which would put the old 8,192 bound at roughly 2,000 to 8,000 edits and the new one at roughly 30,000 to 130,000 edits. Exact counts need a dictionary print from `a61a4575d9650d7e2`.

Other constants of the size classes on the member read path (`🚪️open`, spr history, store document, replication format and codec), by name search:
| Constant | Effect |
|---|---|
| `RetainedSprVerification` defaults: file 64 MiB, frame 1 MiB, 8,192 records | the dictionary scan overrides records and frame (04); file 64 MiB is about 50,000 boxes; other users of the default keep it |
| local genesis `COMPARE_BYTES` 4,096; `min(4096)` in retained codec and fold; 65,536 capacity in hydration metadata; `maximum_items: 1024` stock; `turns < 1024` in catalog retirement | per-turn chunk or turn-local sizes, not limits on the history [judged from the line, not traced] |
| replication codec `max_file_len` 16 GiB | not binding |

The search covered those literal values only; bounds written as other numbers or expressions are not covered, so I cannot promise there is no further one. The 5,000-edit law is asked of `a61a4575d9650d7e2`.
