# Large IFC files and file-taking actions (exchange, 2026-12-22)

## Where 8 MiB comes from
| Limit | Value | Where | Kind |
|---|---|---|---|
| `GUEST_HOST_ANSWER_CEILING_BYTES` | 8 MiB | `🧰️framework/🔨️modules/⏱️trace/🧮️memory` | policy (keeps one assembled host answer from trapping `cabi_realloc`) |
| `SHARD_COMMAND_MAXIMUM_PAGES`, `COMMAND_MAXIMUM_BYTES` | derived, 8 MiB | shard wire, command ingress | derived policy; this is what the browser Open route enforces |
| `import-media` reserved job | 8 MiB | `🔌️plugin/👷️job/🏛️reserved` | policy |
| `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` | 16 MiB | wire contracts, spr archive | policy; caps the resulting model |
| natural decode contract | 32 MiB output, 8192 items | `natural_decode_contract` | policy |
| `GUEST_LINEAR_MEMORY_MAXIMUM_BYTES` | 512 MiB (refusal at 85 %) | wasm-ld `--max-memory` | policy, the practical ceiling |
| `NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES` | 512 MiB | natural-source gate | policy |
No 8 MiB limit is technical.

## Path
Natural source (pages of up to 64 KiB, command kind 241) -> `NaturalSourceGuest` -> paged source -> streamed decoder (at most one work slice per turn; progress and cancel between slices) -> `IfcCursor` (statement splitter, parses in 32 KiB batches, keeps geometry compact, drops record classes no mapping reads) -> the one IFC mapping.

## State
Live, uncompiled: `S/🚪️io/📥️import/🏗️ifc/🌊️stream` (cursor, fixture, tests: every two-chunk cut of a small file and chunk sizes 1, 7, 4096, 65536 on house 2x3/4 and office give the one-piece model), `📖️reader` (`Geometry`), `🪑️components`, `S/🚪️io/📄️natural-file` (decodes through the cursor).

Patch `ifc-large-files-1222.patch` (27 files, `git apply --check` passes, not applied, uncompiled): `NaturalFileStream` + `build/admit_streamed_natural_decode`, BIM wiring, `PAGED_MAXIMUM_BYTES` 96 MiB, IFC codec `binary: true`, fast transfer and the `action` wire field (below).

## Measured memory
Estimate of wasm32 layout from a script over the Part-21 instances (not a native measurement). Retained bytes per file byte:
| File | one-piece tree | compact cursor |
|---|---|---|
| house 2x3, 0.22 MB | 5.60 | 2.01 |
| house 4, 0.10 MB | 6.79 | 3.27 |
| office 4, 1.37 MB | 6.68 | 2.90 |
| synthetic brep, 7.12 MB | 4.88 | 0.91 |

With about 380 MiB usable (435 MiB refusal line less an assumed 50 MiB baseline): about 90 MB typical and 200 MB brep-heavy while the paged source is held in the guest; about 120 MB / 200+ MB if pages are consumed on receipt. Office model is about 0.1 byte per IFC byte, so the 16 MiB archive cap is reached near 160 MB of IFC.

## Not done, in order of weight
1. The browser driver is written (host-surfaces) but has never crossed a real guest.
2. The guest still accumulates the whole paged source before decoding. Holding no original text needs `NaturalSourceGuest` to hand each page to the stream and drop it (change in the custody code under `🎞️media/📥️original-media`).
3. The final mapping runs in one turn (no progress or cancel during it).
4. The cursor skips the IFC 2x3 catalogue validation that `decode_ifc2x3` runs.
5. File-taking actions: only the wire field is in the patch; the guest refuses a prepare that carries `action`.

## File-taking actions (design, one mechanism with Open)
```rust
pub struct FileActionSpec { pub action: &'static str, pub accept: &'static str, pub media_type: &'static str, pub maximum_bytes: u32 }
// trait ArtifactEditor
const FILE_ACTIONS: &'static [FileActionSpec] = &[];
fn file_action_stream(action: &str, args: Option<&DslValue>, snapshot: &Self::Snapshot) -> Result<Box<dyn NaturalFileStream<Vec<Self::Mutation>>>, MediaError>;
```
Same transfer, decoder cursor, limits, progress and cancellation as Open; the result is published as one mutation batch, never a load. The handle is the natural-source operation (operation, generation, instance). It lives only in the guest instance that picked the file and is never written into a command or the event log. Another participant or a hub cannot execute the file step: replicas receive the mutations; a command replayed without the live operation is refused as "file not held here".
Needs: the TS host driver (item 1), an action purpose in the natural-source declaration and gate, a publication branch in the reserved natural-source job, and the trait members above. It is custody code that cannot be written safely without compiling, so it should be its own change with a compiler available. Until it exists, DXF, image, PDF and BCF actions are bounded by their own command budget (at most 8 MiB).

## Stdio IFC editors
Verified: all six declared an `.ifc` codec but no decode owner, so the framework default refused every open ("no original controlled decoder"). Fixed live (uncompiled) with the buffered controlled decoder on their existing `decode_natural_file` (one decode turn, 8 MiB transfer limit). They keep the whole-file parse, not the BIM cursor. The same defect applies well beyond IFC: of 79 editors declaring a natural-file codec, about 9 had a decoder before this work.

## Transfer (second round)
4 KiB came from reusing the shared command page (`COMMAND_PAGE_MAXIMUM_BYTES`); it is neither a bridge limit nor a budget.
- A natural-source page is 1 to 65,536 bytes (one guest memory page, the contiguous-allocation ceiling); pages are consecutive. The gate counts bytes, so the native host's 4 KiB pages stay valid.
- Up to 16 pages are staged before one turn. The turn copies in order as far as its grant goes and answers one receipt: `accepted n` (all pages up to n are in), `pending n` (page n still copying; poll without staging) or `retry`. Pages past n are discarded and restaged.
- Estimate, not measured: 100 MB is 1,600 pages. With 1 MiB copy and 128 items per turn (`🏛️host-driver-policy.json` admission) about 4 pages complete per turn, so about 400 turns, plus restaging. A grant below 64 KiB copy per turn needs several turns per page.

Review fixes: the staged pages are replaced at every turn and a control turn discards any left over, so it always runs (`natural-source-test.rs`: cancel with a page staged, partly copied, acknowledged). The streamed decoder takes 4,096-byte slices for as long as the step's time (7.5 ms) and fuel last, one fuel unit per slice, checking cancellation before each (`🔬️streamed-decode`). The BIM `IfcCursor` has no per-turn limit of its own. None of these tests has run.

## Archive size and the 16 MiB ceiling
Office fixture: IFC4 1,365,240 bytes, model snapshot 133,750 bytes of compact JSON (element counts of the two agree), 0.10 byte per byte. At that ratio 90 MB of IFC is about 9 MB and fits. Not a wall for a typical file. A property-heavy file at an assumed 0.3 would be about 27 MB and would not; the house fixtures no longer match the house asset (7 walls against 30), so they give no second ratio. Neither the pack encoding nor the history share of the archive is measured.
Raising it is not in the patch: `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` (spr archive schema, and `wire-contracts` TypeScript), pin `DOCUMENT_ARCHIVE_CONTIGUOUS_REOPEN_MAXIMUM_BYTES` to 4 MiB instead of a quarter, and rewrite the laws that state 16777216 (`admission.json`, `📦️large-archive`, `🧭️reopen-route`). Measure a real import first.

## Contract agreed with host-surfaces (TypeScript half)
- Capability: argument defaults `fileAccept`, `fileMediaType`, `fileMaximumBytes` on the import action.
- `NaturalSourcePrepare.action: Option<{id, args: pack bytes}>` (absent for Open); args are those of the `RequestFileOpen` effect. Declaration for an action: `{formatKind: id, extension: the picked file's (in fileAccept), mediaType, binary: true}`.
- `NaturalSourceWireAck` gains optional `consumedBytes: u32` and `fault: bytes` (packed `Fault`).
- The `action` field and its WIT record are in the patch. Guest handling, `consumedBytes` and `fault` are not.

## File actions, Rust half: `file-actions-1222.patch` (not applied)

Passes `git apply --check` against the live tree of 2026-12-22 with `ifc-large-files-1222.patch` applied. Never compiled, never run.

Signature for an editor:

```rust
const FILE_ACTIONS: &'static [semio_plugin::FileActionSpec] = &[FileActionSpec { action, accept, media_type, maximum_bytes }];
fn file_action_stream(action: &str, args: Option<&DslValue>, snapshot: &Self::Snapshot) -> Result<Box<dyn NaturalFileStream<Vec<Self::Mutation>>>, MediaError>;
pub trait NaturalFileStream<T>: Send { fn push(&mut self, chunk: &[u8]) -> Result<(), MediaError>; fn finish(&mut self) -> Result<Option<T>, MediaError>; }
```

- The action declares the same `accept`, `media_type` and `maximum_bytes` in its argument defaults `fileAccept`, `fileMediaType`, `fileMaximumBytes`; the TypeScript half reads those.
- `finish` is called once per bounded step until it returns `Some`; it covers Open too, so the BIM mapping runs in steps.
- The mutations are published as one batch. The file reaches no event. An action that yields no mutation fails.
- Another machine or a replay only sees the mutations. A natural-source handle names one instance and lifetime, so it is refused (`Stale`) anywhere else.
- Arguments of the pick (`args`) are decoded as a pack wire value.
- Not included: the `consumedBytes` and `fault` acknowledgment fields, so a refusal reaches the host without its reason.
- Tested by fixture: declaration matching and stepped finishing. No test drives a file action through the mounted job.

Live already, without the patch: `ifc::map` hands the turn back after every pass and every 64 items of the long passes, and `IfcCursor::finish_step` polls it one step at a time (test and `leastSteps` in the stream fixture). Single passes that are not split: `Doc::new`, spatial, materials, types, ceilings, zoning, options, ramps, curtain walls, horizontal, circulation, sweeps, attachments, energy, templates.

## Job test: `file-action-job-test-1222.patch` (not applied, never compiled or run)

Fake editor = `SurfaceEditorFixture` with one action `importCounts`. The test drives the guest source (offer, begin, 64 KiB pages, complete, receipt) and the mounted app exactly as the reactor ops do, but not through reactor events. Cases in `🧫️fixtures/🫴️file-action-job/🔣️.json`, each followed by a successful action on the same instance. Adds two path dependencies to the surface-fixture package, so `Cargo.lock` changes.

Refusal reason (`fault`) is not in the acknowledgment: it needs a WIT change. `record natural-source-ack` in `🔌️plugin/🧬️schema/📜️reactor.wit` gets `fault: option<list<u8>>`; the same field goes on `NaturalSourceWireAck` (replication ingress and kernel JSON), the host conversion and component codec; the guest has to carry the mounted operation's fault into `NaturalFilePublication` and pack it on the terminal receipt. The TypeScript half already reads `fault`.

## Receipt notice: `ack-fault-1222.patch` (not applied, never compiled or run)

Applies after `file-action-job-test-1222.patch`. `git apply --check` passes in that order.

Wire: `natural-source-ack` gains `notice: option<list<u8>>` (jco: `notice`), a packed value `{ code: string, severity: "info" | "warning" | "error", params: { name: string } }`. It is set on the terminal receipt of phase `complete`, for success and refusal. It is absent after a cancel, on a refused `prepare` and when a success has nothing to say. Bounds: code 96 bytes, 8 params, name 32 bytes, value 256 bytes. The shell words it like a fault: framework notices first, then the app's `fault_notices`.

Guest API:
- `NaturalFileNotice::new(code, Severity).with(name, value)`.
- `NaturalFileStream::take_notice(&mut self) -> Option<NaturalFileNotice>`, default `None`. It is asked once, after the last `finish` or after an error. Existing streams compile unchanged.
- A `MediaError::Payload` whose message is itself a code (`natural-file.secret-rejected`, `bim.bcf.nothing-new`) passes through as that code. Any other message becomes `file-import.refused {detail}`.

Framework notices added (EN, DE, Rust, TypeScript, fixture): `file-import.failed`, `file-import.refused {detail}`, `file-import.nothing`, `file-import.arguments`.

Not in the patch:
- TypeScript reading of `ack.notice` (`PluginRuntime/📚️natural-source`, host-surfaces). It reads `ack.fault` today, which no guest sends.
- The wgpu shell still says `natural-source.refused`: `📂️natural-source.rs` also builds in the media-transfer crate, which cannot decode pack.
- BIM IFC open keeps its omissions as the issue `ifc-import-report`. A notice would not replace that list.

`Cargo.lock` for the job test (only the root one), package `semio-plugin-surface-fixture`, two lines in `dependencies`:
- `"semio-framework-replication-command-ingress",` after `"semio-framework-pack-json",`
- `"semio-plugin-decl-media",` after `"semio-plugin-decl-emission",`
