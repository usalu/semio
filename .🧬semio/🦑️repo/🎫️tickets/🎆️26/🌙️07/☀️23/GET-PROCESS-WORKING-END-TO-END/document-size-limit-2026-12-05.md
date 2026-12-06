# Process document size limit, loader stall and viewer-copy

Recorded 2026-12-05. Ticket `GET-PROCESS-WORKING-END-TO-END`.

## Root causes

1. Two limits for one document. `PROCESS3D_DOCUMENT_MAXIMUM_BYTES` was a literal `512 * 1_024` retained footprint while the store opens one member envelope of at most `ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES` = 262,144 bytes. The 660-step escape-heavy fixture (256-byte labels, about 484 encoded bytes per step, about 320 KB) was admitted by the host and rejected by the store at member open (`MemberOpenRejected { ordinal: 1, Capacity }`, stage `snapshot-open`).
2. The rejection never ended the load. The replacement stayed in `RetiringRejectedMembers` with the rejected member open still `member-open.active`, and the archive stayed at 12,687 of 12,692 records for 1,000,042 polls. No typed error was ever produced because the oversize envelope was only discovered deep in the member decode, after admission.
3. Scenario `viewer-copy` failing at VC0 is a different cause. VC0 never opens the Actions pane, but the `k/n Steps · vol m³` status line that `h.steps()` parses renders only there (compare `process-actions-history.json` H0 and locale L0, which call `h.actions()` / `h.openActionsPane()` first). The attempt-9 report shows the Artifact panel with the four step rows but no status line, so VC0 timed out, `window.__copyDemo` and the clipboard observer were never armed, and VC3, VC4, VC5.x, VC6 and VC7 cascaded (`window.__viewerCopied is undefined`, predicate `demo.volume` on `undefined`). It is not the store limit (the demo has four steps) and not load starvation.
4. The oversize-copy law was unreachable. A loadable document is at most 262,144 encoded bytes; an escape-heavy step costs about 484 encoded bytes and 1,702 JSON bytes (3.5 times). The loadable maximum is therefore about 920 KB of clipboard JSON, under the 1 MiB ceiling `CLIPBOARD_TEXT_MAX_BYTES`. No loadable document can reach `clipboard.copy.too-large`; only the encoder (already law-tested at the exact byte boundary in `viewer_retained_copy_encoder_enforces_exact_utf8_limit`) can.

## Design decision

The store's member envelope maximum is the single source of truth (it is already a constant in about 800 fixtures, grants and schemas: release `262144` in the snapshot-clone metadata schema, the birth, retirement and hydration fixtures, the 4x close allocation and retained VCS derivations). Raising it to 512 KiB would silently invalidate the fixed 256 KiB release and close grants in those lanes, which is the same class of stall as the one found here. The host therefore derives its bound from the store, as raster already does, and the fixture documents the owner.

Consequences accepted by design:
- A document the host admits has retained bytes at most the store maximum; its encoded envelope is within about 1.2 times its retained size for snapshot-only documents, so history-heavy documents may still be refused by the store. That case now ends in the typed error below, not a spin.
- The 660-step escape-heavy document is no longer loadable. The "largest loadable timeline" law uses 400 steps (about 194 KB encoded, 681 KB clipboard JSON, above the 256 KiB transport page and below the clipboard ceiling).

## Fix

- Shared limit: `PROCESS3D_DOCUMENT_MAXIMUM_BYTES = store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES` in the Process host envelope. The schema-first fixture `retained-route-laws` now carries `documentMaximumBytes: 262144` plus `documentMaximumBytesOwner { source, symbol }`; the TypeScript law reads the owner declaration and fails if the host restates a literal or the owner drifts (two hostile mutations added).
- Fail fast with a typed, localized error: `OriginalDocumentArchiveAdmission` phase 1 (`document-archive-load`) now refuses an archive whose member envelope exceeds the store maximum, before any member is opened, with `plugin.document-load.member-too-large` and parameters `ordinal`, `bytes`, `maximum`. English and German texts added to the three kernel label owners (Rust history, TypeScript notice labels, framework-notices fixture). The check is one step of the existing bounded, cancellable, progress-charged admission frontier.
- viewer-copy scenario: `gen-viewer-copy.py` opens the Actions pane (`h.actions()`) in VC0, VC4, VC5.x and VC9; `process-actions-viewer-copy.json` regenerated.
- Oversize-copy law: the mounted 660-step refusal law is replaced by `viewer_retained_copy_publishes_largest_loadable_timeline_within_the_clipboard_limit` (400 steps, success, JSON under the ceiling) and `viewer_large_timeline_beyond_the_store_member_maximum_is_refused_by_the_host_envelope` (660 steps refused by the host). The encoder boundary law stays the exact refusal law. The browser size scenario now uses 200 and 400 steps and derives refusal from the fixture size instead of the count (both are copy-success cases).

## Follow-up (second pass)

- Retained versus encoded, closed by design. The store now owns a second schema-level constant, `ARTIFACT_ENVELOPE_RETAINED_SNAPSHOT_MAXIMUM_BYTES = ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES / 2` (131,072), and the Process host derives `PROCESS3D_DOCUMENT_MAXIMUM_BYTES` from it. An encoded snapshot is about 1.1 times its retained size and the other half of the envelope is left to the edit history, so a host-admitted document's whole envelope stays under the store maximum. Admission checks both: the host bounds retained snapshot bytes, archive admission bounds the encoded member envelope (`member-too-large`). The fixture records `documentMaximumBytes: 131072`, owner symbol, envelope symbol and divisor; the TypeScript law reads the store source, checks `= ENVELOPE / 2` and the arithmetic, and rejects three hostile edits (literal, owner drift, dropped divisor). The largest-loadable law is now 250 steps (about 117 KB retained, 121 KB encoded, 425 KB JSON); 660 and 400 steps are refused by the host.
- Stall, what the code actually does. The 1,000,000-turn spin is the test harness with a frozen fixture clock (1,000 us), which never reaches the 30 s `DOCUMENT_ARCHIVE_WAIT_CEILING_US`; in production the stall policy ends a silent load as `plugin.document-load.failed` after 30 s. Two changes: (1) when the replacement records a refusal other than cancellation, the load now requests its typed `plugin.document-load.failed` fault at once (`ArtifactStoreReplacementRefusal::load_fault`, law added), through the same terminal path the stall expiry uses, so the retirement runs under the load's own cancellation and the reported cause is the refusal's leg and detail instead of the internal replacement code; (2) `drive_rejected_members` now names a wait gate whenever a turn moves nothing, instead of returning idle silently, so the stall policy and live diagnostic say what the retirement waits on.
- Still unproven: why the retirement of the rejected `snapshot-open` made no progress with a funded quote. The strongest hypothesis from the code is that `InitialMemberStoreOpen::close_step` caps its copy grant at `fuel_remaining - 1` while `plugin_turn_admitted` never compares a quote with fuel, so a quote above the turn's fuel is "funded" yet unpayable. This needs a native repro with an oversize pages owner and was not possible without a working native run.

## Not fixed (latent)

The `RetiringRejectedMembers` stall for a member rejected with `Capacity` after admission (for example a history-heavy envelope that passes the new bound but exceeds a birth demand) is not root-caused: `drive_rejected_members` returns an idle `Progress` whenever the grant does not fund the next demand, with no wait gate or fault. It needs a native repro; the new admission check removes the known trigger.

## Tests

| Suite | Result |
| --- | --- |
| `run-document-size-ts-law.ts` (Process retained-route law, new owner check and two hostile mutations) | red before the fixture and host change (`documentMaximumBytesOwner` undefined), green after |
| `viewer-copy.test.mjs` (new: every step reading the Steps status line opens the Actions pane) | red before `gen-viewer-copy.py`, green after regeneration |
| `test-viewer-copy-controller.py` | 10 passed after the 200/400 count change |
| kernel `framework-notices` and `history-notices` TypeScript twins (new `member-too-large` row) | 5 + 2 passed |
| Native: host `document_maximum_is_the_store_member_envelope_maximum_and_refuses_the_step_beyond_it`, plugin `every_refused_whole_document_load_is_named_and_told_in_every_locale` (new member-too-large case), kernel Rust `framework_notices`, viewer `mounted-copy-archive` (400-step success and 660-step host refusal) | written first, NOT RUN: `repo cargo` stayed queued in capacity admission (7000 MB request behind other agents' grants, position 3) for the whole session. The host run is still queued; its log is `🗑️generated/document-size-host-test.log`. |

Not verified natively: the 400-step figures (about 194 KB encoded, 681 KB JSON) and that `ProcessStep` is large enough (about 208 bytes) for 660 steps to exceed the host bound are derived from the 200-step archive (96,699 bytes, 340,401 JSON bytes) and struct layout, not measured.

## Static review (host wedged, nothing compiled)

Checked by reading: imports (`ArtifactStoreReplacementRefusal` already imported in the archive ladder; `semio_plugin_decl_app` is a dependency of the document crate; `store` is in scope in the archive-load, folder-reload and retained-laws files), `Copy` use of the refusal in `load_fault`, the borrow of `store_replacement_jobs` beside the live `active` load (same pattern as the neighbouring code), `leg()` visibility inside the vocabulary module, the new store re-export, and the wrapper around `drive_rejected_members` (same signature). The kernel notice tables agree: Rust history, TypeScript labels and the fixture list the same 111 codes in the same order, and the fixed array length `[...; 111]` equals that count. The TypeScript law and fixture agree on 131072 = 262144 / 2. Risk left: the new wait gate in `drive_rejected_members` changes what the stall diagnostic names, not scheduling, but is unverified.

## Verify after reboot

Run from the repository root, one at a time, each through `repo` admission:

```
repo test-file -- "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️retained-laws/🦀️.rs"
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-host --lib document_maximum_is_the_store
repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-document-media --lib refusal_load_fault_laws
repo cargo --store=shared --configuration=prototype -- test -p semio-plugin --test folder-reload-route every_refused_whole_document_load
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-viewer --test mounted-copy-archive
repo cargo --store=shared --configuration=prototype -- test -p semio-framework-kernel framework_notices
bun .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/run-document-size-ts-law.ts
bun .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/viewer-copy.test.mjs
python3 .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/test-viewer-copy-controller.py
```

Package names for the plugin, document and kernel crates are inferred from path and may need a `repo show projects` lookup. `repo test-file` can sit at "Capturing a consistent source snapshot" on a busy shared tree; use the `repo cargo` form then.

## Verification attempt after host recovery (still no native verdict)

- `repo cargo ... test -p semio-s-artifact-process-process3d-host` failed before compiling: "Case-sensitive host filesystem required for a directory partition" while allocating the `b/l` store under `~/Library/Caches/semio/state/3f08bbea`. The data volume is plain APFS (`File System Personality: APFS`, case-insensitive), so the directory-partition fallback cannot work here.
- `repo test-file` on the host retained-laws file: `NOT VERIFIED (no capable worker): managed tool rust`.
- `repo tools setup toolchains rust` and `repo dependencies ensure`: internal error, `@semio-tech/process` resolves through `🧰️framework/🛍️products/🦑️repo/node_modules` to `.cache/b/d/m/j/a1806829b71d992496b2/w/125/node_modules`, whose storage image no longer exists.
- Needed from the host owner: a case-sensitive volume or restored cache images, then the commands in "Verify after reboot".
