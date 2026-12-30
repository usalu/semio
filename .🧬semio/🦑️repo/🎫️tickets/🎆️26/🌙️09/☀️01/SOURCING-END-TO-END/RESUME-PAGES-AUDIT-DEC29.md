# Pages staging audit, 29 December

Read-only inspection of the other chat’s handover and the Pages directory; no build, browser, or Pages mutation was performed. The other ticket is [SOURCING-TYPOLOGY-PRODUCTION](../../../../12/☀️22/SOURCING-TYPOLOGY-PRODUCTION/report-dec29.md).

The staged Pages manifest identifies site `26e071997946c958`, 275 files, 92,831,773 bytes. The other ticket’s `report-dec29.md` identifies this as build n, uncommitted, built from private `/Users/ueli/t/s26`; S26 has not been merged into the shared tree. The audit read the manifest, not all its file digests; `verify-pages.py` in that ticket is the prior owner’s whole-folder verifier, not run here. The manifest identity is not proof of deployment or current-source equivalence.

## Qualification evidence

`journeys-dec27.md`, round 9 (build n, port 6406, `r9-*.json`): bilingual journey, selection, switching, typologies, images, unknown, persistence, transfer, and representations passed. History: 30/30 plus 11/11 twice in each language. Controls across three runs: en 16/16, 16/16, 13/16; de 14/16, 14/16, 16/16. Surfaces en 43/44, de 42/44; editing en 25/26, de 26/26. Changed-document reload first row: 2.4–4.3 seconds over 20 runs. This is not a clean end-to-end pass.

## Gaps and next actions

- Undo after slider drag is applied but pool and Details can remain stale. In S26 only, uncompiled and untested, `OverlayPaint::leaves_bodies_stale` in `🔌️plugin/🛠️tool-machine/🦀️.rs`, set in `🧵️instance/🖼️render/📥️staging/🛠️tool-machine/🦀️.rs`; law `🛠️tool-machine/🧪️tests/🖼️overlay-paint`. Compile and run the law before rebuilding and repeat controls in both languages.
- Viewer Copy then Editor failed in build n in both languages. The report says the S26 shell fix was tested 6/6 and built as `/Users/ueli/t/site/s26-o` with guest n, but was not published. Qualify the combined intended release; do not assume the staged build contains it.
- Rare replay decoder crash occurred once in build h and reproduces natively with `repaint-gap-law-draft-dec29.rs`; the intermittent `curation_undo_redo_then_minimum_set_clear_and_sort_settles` law also fails at redo. Investigate both before claiming reliability.
- Build n recorded one each: Cancel “stopped” disappears and geometry computes; No example retains 282 rows after restock; plus click during restock does nothing. Reproduce with the other ticket’s journey and settle probes.
- S26 has no TypeScript type check; `semio-plugin-tests-12-2` fairness law fails. Reconcile S26 changes with the shared tree using the other ticket’s `merge-*-dec27.md` reports and run relevant qualification on the actual resulting source before staging.

Source: `SOURCING-TYPOLOGY-PRODUCTION/report-dec29.md`, `journeys-dec27.md`, `settle-dec28.md`, and staged `semio-site.json`.

## Shared-tree comparison (read-only, no builds)

Paths below are relative to `🧰️framework/🛍️products/💻️os/🔨️modules`. The two reported S26 changes are **not present as the same implementation** in the shared tree; the shared tree has independently evolved, so source comparison does not establish whether an equivalent behavior already works.

### Viewer Copy and role switch

S26 `📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts` uses `withTypedOperationCall(..., false)` for both `timer#` and `job-completion#`. Shared tree lines 177 and 231–234 omit that argument, defaulting to true in `📬️typed-result/🟦️.ts:416`. Shared router has an additional `startedOperations.has(...)` guard at line 267, absent from S26. It may prevent adoption of already recorded operations, but does not demonstrate equivalence for an unowned first page; inspect that custody contract before changing it. The S26 `📬️typed-result/fault-adoption.test.ts` and its JSON fixture are absent in shared; shared `fault-notices.test.ts` covers non-adoption for a window refresh, a different caller.

S26 `🏛️ShellHost/📐️layout-hotkeys/🔸️apply-named-layout/🟦️.ts:144–188` queues switches and waits for session work using `awaitQuietSessionV1`, 120-second budget and busy/refusal messages from `🔀️surface-switch/🟦️.ts:279–297`. Shared file lines 166–200 instead calls `roleSwitchRequestV1`; the S26 wait symbols are absent. Smallest coherent integration is the two non-adopting delivery calls with a behavioral router regression for both paths, plus a bounded, observable role-switch wait/retry adapted to the existing shared role request and session lane contracts, preserving its newer guards. Validate the S26 Copy reproduction and both-language notices; do not overwrite the diverged files wholesale.

### Overlay repaint after undo

S26 `🔌️plugin/🛠️tool-machine/🦀️.rs:246–250` defines `OverlayPaint::leaves_bodies_stale`; `🔌️plugin/🧵️instance/🖼️render/📥️staging/🛠️tool-machine/🦀️.rs:234` compares the pre/post refold and sets `self.tool_runs.document_dirty=true` when not closing. Neither sentinel appears in the shared corresponding files, and `🔌️plugin/🛠️tool-machine/🧪️tests/🖼️overlay-paint` is absent. Smallest candidate is the before/after overlay snapshot and stale predicate, dirty marking at the same funded retirement boundary, and the fixture law integrated with shared current tests. Inspect the divergent retirement ownership and existing dirty propagation first; the S26 candidate was never compiled or tested and a predicate-only law cannot establish an actual undo repaint. Add an end-to-end law or repeat the slider/undo probe against the resulting build.

## Current-view actuator follow-up

Read-only source scan found `dispatchCurrentViewControlV1` only at its definition in `📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️last-picture/🪞️shown/🟦️.ts`; no production mounted caller was found. The existing camera ingress and destination reports describe missing authenticated destination selection, exact preview scope, and guest validation. Generic UiDocumentStore intent is untrusted; a trusted command port must preserve host-verified capture and original operation authority rather than pass claimed IDs through generic input. The cargo/app handler requires scoped capture and parent document, but reported operation context does not itself authenticate photo selection or live mount; wire and test that ownership before enabling the action. These findings do not establish that a specific existing port has all required authority.

The other ticket reports build n bilingual images 7/7, but its report does not establish a staged orbit/capture/reload comparison of the actual lens and pose, nor continued manual editing after this proposed integration. Real staged manual-camera and current-view end-to-end proofs remain unverified. No build or browser was run in this audit.
