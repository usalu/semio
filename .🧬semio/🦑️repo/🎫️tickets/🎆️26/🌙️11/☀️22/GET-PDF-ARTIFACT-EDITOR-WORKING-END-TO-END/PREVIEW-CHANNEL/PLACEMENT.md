> **Superseded on 2026-12-23** by `DESIGN.md` and `FEASIBILITY.md`; the patches named here were deleted. Kept for the traced progress path (section 1), window identity (section 4) and crate sizes.

# Preview channel: placement (2026-12-23, prepared, not applied)

Nothing was compiled or typechecked. Rust in `01-framework.patch` is unverified (rustfmt is not installed for the pinned toolchain either). The TypeScript test of `02` ran on a copy with `01` + `02` applied: 4 pass.

**The channel is not end to end.** Delivered: the slot, the cursor method and the receiving rules. Not delivered: job hook, carrier, shell wiring, rendering, PDF decoder.

Shorthands: `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `R` = `…/📺️renderer/🧑‍🎨engine/🧱️elements`, `JOB` = `P/📜️declaration/📥️natural-file/🦀️.rs` (line numbers before the small-fuel patch).

## 1. How progress of a natural-file import reaches the browser today (read from code, not observed running)
- Paged route (PDF above the contiguous limit): the only number the shell's task shows is upload progress from the host's own loop, `progress(offset, extent + 1)` in `R/🔌️PluginRuntime/🚚️handle-turn-drive/natural-source-exchange.ts:112,126,129`. It rests at `extent/extent+1` while the guest decodes.
- Guest side: decoder `Progress` (`JOB:333`) becomes a reserved-job checkpoint; the mounted operation folds it into `operation.progress` (`P/🧵️retained-command/🔄️full-operation/🦀️.rs:645`); `take_operation_progress_scope` (`P/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs:84`) dirties the surface; `render-surface` (`…/🪢️members/📥️staging/🖼️render-surface/🦀️.rs:100`) draws it into **that instance's** UI, sent as retained UI patches.
- That instance is not published to a window until `commit`, after `importInto` returns (`R/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx:590`ff). So the guest-rendered progress is very likely invisible during the open.
- `Event::JobProgress` is host to guest (the wgpu bridge sends an empty one, `🖼️render-and-turn-drivers/🟦️.ts:167`). `JobProgressOverlayStore` is not on this path. `events.wit`, the kernel event and the progress overlay are all the wrong carrier.

## 2. Carrier
**Recommended inside the approved design:** a new typed-operation result lane `preview` (tag 20). Pages are 4096 B, already framed with operation, generation and sequence, acknowledged one by one, routed by `token.receiver`, and the diagnostic lane already sends one value in fragments. No WIT change. A 4 MiB value is at least 1025 pages and as many acknowledgements; the time this takes is **not measured** and is the main risk.

Path: cursor `take_preview` → job → completion cell (`ArtifactToolCompletion`, which owns, replaces and retires the bytes) → mounted operation pages it → `TypedOperationRouter.accept` → assemble → `receiveJobPreview`.

**The design has a problem that should be decided first.** The page painter is guest code (`✏️editor/🖼️page`); the host cannot paint a `stdio.pdf` value. With the design as written the value goes guest → host → a second guest instance that renders it. The alternative: the importing guest renders its own preview, and the shell publishes that instance early in read-only mode. No payload crosses, no new lane, UI patches carry it like progress. It changes design step 4, so I did not adopt it.

Rejected: progress overlay (no payload allowed, not on the path); `job-step` running bytes (the import is not a spawned job; the spawned reserved job only copies its input, `⚛️reactor/💼️jobs/🏛️reserved/🦀️.rs:89-116`); a pull export like `take-segmented-download-chunk` (same page size, plus WIT, reactor and host changes).

## 3. Version markers
The two patches change no wire format, so none. With lane 20: `TypedOperationResultLane` + `renderer_tag` + `accepts_renderer_tag`; TS `TYPED_OPERATION_RESULT_LANE_MAX` 19 → 20 (`🖼️wire-turn/🔖️turn-result/🟦️.ts:240`); fixture `📬️typed-operation/🧪️tests/🔣️lanes.json` (20 becomes accepted). `CHANNEL_VERSION` (`📡️spr/🧵️channel/🦀️.rs:28`), `APP_CHANNEL_VERSION` and `BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION` are all 26; **not verified** whether result lanes fall under them. If in doubt move all three to 27. Page magic stays: the framing does not change. No `semio:framework` WIT change.

## 4. Which window started the open
There is no window yet on the guest side. The identity is the fresh instance id: `openNaturalFile` creates the instance, imports into it, then publishes it (`📤️document-transfer-tabs/🔶️scope/🟦️.tsx`, `importInto` at 590), and pages carry it as `token.receiver`. The initiating window is known only to that shell closure, which must hold the slot. Every password retry creates a new instance (`openNaturalFileWithSecretV1`, `R/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts:150`), so the slot belongs to the attempt.

## Files and limits
Crate numbers from `measure-named-crates.ts` before; "after" is estimated from file bytes, not re-measured.

| file | crate | before | after |
|---|---|---|---|
| `…/💼️job/📨️publication/🖼️preview-slot/🦀️.rs` (new) + `🦀️.rs` | actor-job-publication | 1657/4000 lines, 72,366 B, 8/32 files | about +60 lines, +2.7 kB, 9 files |
| `…/🖼️preview-slot/{🧬️schema,🧪️tests}` and `🟦️.ts` | tests, data, TypeScript | | not Rust source |
| `…/🗂️natural-file-and-media-artifacts/🦀️.rs` | decl-natural-file-media | 428 lines, 27,042 B | 431, 27,318 B |
| `JOB` | decl-surface | 3543 lines, 254,479 B | unchanged by these patches |

No split needed, no `Cargo.toml` change.

### decl-surface
Small-fuel takes `JOB` from 41,472 to 41,191 B (−281 B, −4 lines), so decl-surface is about 254,198 B after it. **Choice:** all logic lives outside (slot in publication, retention in the completion cell); `JOB` gets one call of at most 281 B, leaving decl-surface no larger than today. Moving the job into its own crate does not work as it stands: it imports `crate::ArtifactEditor` and `crate::EditorApp`, and `🖊️editor-app/🦀️.rs:133` and `✏️artifact-editor-trait/🦀️.rs:225` in the same crate name `NaturalFileImportWork`, so the move would be a dependency cycle.

### Remaining work for carrier lane 20
| step | crate (measured) | room |
|---|---|---|
| completion cell: offer, replace, retire | decl-app, 243,100 B (92.7 %) | 19,044 B |
| lane variant | semio-framework-actor, 155,984 B | ample |
| paging | put it in semio-plugin-result-page, 42,215 B; retained-command-operation is at 244,172 B (93.1 %) | ample |
| TS assembly, shell slot, read-only surface | TypeScript | |

## Order and rebuild
1. `SMALL-FUEL/small-fuel.patch` (no shared file with these).
2. `01-framework.patch`.
3. `02-typescript.patch` (needs 01's schema and fixtures).

`git apply --check` passed for 01 alone and for 01 then 02. Rebuild: publication and natural-file-media with their dependents. Then run the publication crate tests and `bun test` on `🖼️preview-slot/🧪️tests/🟦️.ts`.

## Open doubts
- `take_preview` and the TS module have no caller yet. Apply them only together with the next step if unused API is unwanted.
- It returns `Option<Vec<u8>>`, not the design's `NaturalFilePreview`: the job already knows `E::DOCUMENT_SCHEMA`, so no type or dependency is needed. The value of that constant for PDF (`stdio.pdf` or `stdio.pdf.1.7`) is **not verified**.
- The slot does not embed `JobProgressIdentity` although the design asks for reuse: it lives inside one operation's owner. Revisit if it is ever stored in a table.
- How the completion cell retires a refused or displaced value on a funded turn is **not designed**; `CompletionRetirement` was not read.
- Whether repository test discovery picks up the new `🧪️tests/🟦️.ts` is **not verified**.
