# Accepted import cancellation diagnostic

## Finding

The timed-out browser driver did not prove a cancellation UI defect. Its original 4,096-object OBJ exceeded the previously observed Pages acceptance boundary (99 objects accepted, 101 refused), so it could be refused before registering an operation.

The first one-mesh replacement still missed Cancel on exact release `f84e0e18924d` (run `20261226T222842334Z-74021-teohzd`). At timeout the Shape pane still had 15 objects, there were no operation progress nodes, no visible Cancel button, and no alert/status text. The model was unchanged. This points to either an admission/guest-memory refusal before a visible running operation or a transient/omitted progress UI; it does not establish a product defect. The one-mesh input was 1,863,492 bytes.

The 99-object 396,214-byte fixture also missed progress on exact release `64240550dc0b` (run `20261226T224512845Z-47552-08w7w6`). Its timeline recorded the Import click, file chooser opening, and Playwright `setFiles` returning. Over the subsequent 20 seconds it recorded no operation node, Cancel button, browser alert/status, or Shape object-count change. The file input had already left the DOM by the final sample. This rules out a missing chooser click, but does not prove that the browser delivered the input `change` event or tell whether the retained import job was admitted then refused. The failure is still before visible progress and before publication.

The real-file chooser run `20261226T225940190Z-83802-jltau9` resolves that distinction. On the second picker, the exact detached input reported trusted `input` and `change` events, `name=accepted-cancel-fixture.obj`, and `size=24450`. The first small OBJ through that same route committed exactly one object (15→16), was saved, and survived reload. The 24,450-byte OBJ then left the count at 16 for 20 seconds with no CAD operation, Cancel, alert, or document-transfer error text. This proves the picker and generic geometry route work; the remaining failure is after selection and specific to the larger OBJ import (or its job ownership/acceptance).

The first direct CDP attempt failed before file selection on run `20261226T225743684Z-78899-0sbgj8`: a page-world `Runtime.evaluate` did not see the input reference placed by Playwright's `ElementHandle.evaluate` world. The current harness instead calls Playwright `FileChooser.setFiles` with the absolute path and captures trusted input/change/cancel events on the exact chooser element handle. That path is verified by the real-file run above.

Attaching the transient picker input to the product DOM is not justified by current evidence. The detached input dispatched trusted input and change events, and the small import worked. The unresolved behavior is downstream of selection.

Source trace: `📂️import-picker/🦀️.rs` emits `RequestFileOpen` with `accept: cad_import_accept()`, `read_as: None`, and the declared byte limit. `document-load-effects/🟦️.ts` routes the issued `originalMedia` loan through `pickOriginalMedia`; that calls `sendOriginalMedia` in 4,096-byte pages, then sends `complete`. For local workers, the runtime uses `openOriginalMediaIngress`; for the browser actor it uses a signed exchange. The source caps the media at 8 MiB, checks source loan identity and ownership at each crossing, and has no mismatch with either test size or page count. A 24,450-byte OBJ is 6 pages; a 422,252-byte scene is 104 pages. `CadPickedImportWork` validates the loan, accumulates the pages with `CadImportRun.step`, admits against available guest memory, then decodes and publishes the edit. The picker tool itself reports no progress; the reserved picked-import job should become visible after page delivery.

One specific silent branch remains unproven: `pickOriginalMedia` returns `cancelled` when its `owned()` predicate fails immediately after `select()`, before `transfer(file)` records `pickedName`. The shell emits a cancellation notice only when `pickedName` is nonempty. This can yield trusted file events followed by no transfer toast or CAD job. No page error/toast appeared in the browser log, but that does not distinguish this branch from job completion/refusal.

## Native limits and evidence

- `🚪️io/📥️import-objects/🦀️.rs` declares `CAD_IMPORT_MAXIMUM_OBJECTS = 512`. Its over-limit path consolidates parts into one mesh; it does not reject the file for having too many objects. The current native integration test `a_file_of_many_objects_imports_in_one_commit_and_reopens` in `🧪️tests/📥️import-and-progress/🦀️.rs` imports 150 OBJ parts and checks that all arrive and reopen.
- `🚪️io/🛡️import-admission/🦀️.rs` sets its byte ceiling to framework `RAW_MEDIA_BYTES`, which equals `COMMAND_MAXIMUM_BYTES`; `🧰️framework/🔨️modules/⏱️trace/🧮️memory/🦀️.rs` sets that ceiling to 8,388,608 bytes. The original-media transport page is 4,096 bytes, so the transport admits 2,048 pages. The CAD import also charges a 24x working-set estimate against available guest memory. The inspected import path has no separate declared face-count limit.
- The known accepted scene payload is produced by `production/full-copy-edge-run.mjs`: clone `full-copy-500.json`, take `models.find(m => m.id === "spatial.shape").semioModel.elements.slice(0, 400)`, then `JSON.stringify` without indentation. The source file is 530,815 bytes; the exact 400-element payload is 422,252 bytes and has previously imported 400 Shape objects in about five seconds. This is a stronger cancellation fixture than the unresolved OBJ and stays well within byte, page, and object limits.

## Ticket-only driver change

`production/import-cancel-accepted-run.mjs` now submits and verifies a small one-cube picker control first, then submits the 99-object fixture above. It records file chooser and file-selection milestones, captures input/change events on the chooser input, and samples operation nodes and Cancel controls from before the Import click through completion/timeout. The strict visible Cancel click, exact post-cancel model snapshot checks, and following one-cube retry remain in place.

With `CAD_CANCEL_FIXTURE=scene`, the driver skips the OBJ preflight and first imports the exact 400-element scene fixture in a fresh context. It then asserts visible Cancel, exact unchanged model state after cancellation, and a valid one-cube retry. This is labelled scene cancellation only if it passes. The generated scene payload was independently checked at 422,252 bytes and 400 elements; no browser run has been made for this mode.

If the Cancel button still does not appear, the failure reports mounted object count, operation progress nodes and text, visible alert/status text, matching Cancel buttons, selected file metadata, a bounded timeline of transient operation/button states, and the visible page text tail. This separates a picker that never supplied the file from a file that arrived but did not expose a running operation or progress control.

## Validation

Ran the driver's bounded fixture validation:

```text
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/production/import-cancel-accepted-run.mjs --fixture-only
```

Results: the OBJ fixture-only check passes at 24,450 bytes, 99 objects, 792 vertices, and 1,188 faces. `CAD_CANCEL_FIXTURE=scene ... --fixture-only` passes at exactly 422,252 bytes and 400 Shape elements. No product build, runtime source, or Pages checkout was changed. The scene cancellation browser gate remains unrun.


## Tasks window cancellation path

The previous scene gate watched only for a CAD-window progress button. That was the wrong surface: the host publishes file movement as a `documentTransfer` task in Tasks, not in the CAD canvas. `ShellHost/document-transfer-tabs/scope` creates the task at file transfer start, updates page progress, and removes it when transfer finishes (source lines 121–143). `TaskManager` renders the task identity/lane at line 709, progress at 728, a row-scoped cancel button at 746, and the mounted window hook at 793. The shell routes document-transfer cancellation to that transfer’s `AbortController`.

The scene driver now opens the visible Tasks panel before the native picker, selects the checked-in full-copy fixture sliced to the previously accepted 400 Shape objects, requires the named `copy.json` `documentTransfer` row, captures row progress/state, and clicks its task-specific Cancel. It requires the row to disappear, the complete model snapshot to remain unchanged, and a one-cube native picker retry to commit. The previous 231234630 run only showed scene completion (15→415) before the old canvas-only Cancel wait; it did not test Tasks cancellation. The OBJ failure remains a separate post-picker diagnostic.

The visible task progress and Cancel control exist only in the Tasks surface; no independent always-visible transfer counter is rendered when that panel is closed. Source trace indicates the host transfer task ends after original-media bytes are handed off; cancellation should therefore be tested while that row is live, not inferred from later CAD operation state.

Updated driver syntax and the scene fixture-only gate are queued behind repository build capacity. The browser gate has not been rerun in this update.


## Exact Tasks cancellation acceptance

The updated Tasks scene gate passed in browser run `20261226T232110226Z-54004-ljmzv9` on candidate `6424`: the native file chooser delivered the scene, the `copy.json` transfer row was visible and cancellable, the trusted Cancel action left the full model unchanged, and the subsequent one-cube picker import succeeded. This closes the missing-Tasks-surface gap for the accepted 400-element scene workflow. It does not claim that a later CAD guest operation was cancelled; cancellation happened through the live host document-transfer task.

A separate `CAD_CANCEL_FIXTURE=verify` no-cancel mode is now available to isolate the earlier OBJ diagnostic. It uses 99 spatially separated cube groups, requires all 99 imported objects to have geometry, and reloads the document to check exact persistence. This mode has not been run in a browser. It does not alter the accepted scene cancellation scenario.


## Follow-up fixture validation

The optional in-flight progress path uses `CAD_CANCEL_WAIT_PROGRESS=1` and waits for a positive value on the same named transfer row before clicking Cancel; the already passing early-cancel default is unchanged. The non-cancel `CAD_IMPORT_VERIFY_ONLY=1` fixture-only check passes for 99 spaced cube groups (25,738 bytes; 792 vertices; 1,188 faces). `repo tools exec --light node -- --check` passes for the updated driver. No additional browser was started.


## Positive-progress cancellation and OBJ result

The progress-enabled scene cancellation passed in `20261226T232646618Z-76131-5jr00x`: the named transfer row had advanced to 4,096 bytes before the trusted Cancel action, then the model remained unchanged and the retry succeeded. This proves cancellation during active page transfer.

The same browser run imported all 99 spatially separated OBJ objects with nonnull geometry. Its only failure was the test’s assumption that all objects should share one mesh-content hash. The importer bakes placement into meshes, so distinct hashes are valid. The verify-only gate now checks exactly 99 unique IDs, nonnull geometry for each, and a byte-for-byte equivalent model snapshot after save/reload; it no longer assumes shared mesh identity or a particular transform representation. The revised driver passed syntax and fixture-only validation.


## 1,660-object archive restore stall

Browser run `20261227T031810822Z-68288-tcgw3l` on `9bd4062ddf58` first saved the 1,660-object drawing successfully (2,497,834 bytes, SHA-256 `a98e7f8df726efc1ebbf979fce52e703f8bf1560377e9e89684d66bf6acffafb`). On reload, the guest reported `Reading records: 2,766,157 so far`, then stopped advancing around 7 seconds. At about 17 seconds the scene became visible, but archive opening remained active and no further record progress arrived. At 27,632,700 μs the guest emitted `plugin.document-load.failed` under its 30,000,000 μs no-progress ceiling; the UI then showed the incomplete-open recovery screen and preserved the old saved document. This is native guest no-progress, not a Playwright timeout or a frontend timer deciding to fail.

The native fault included `phase=AwaitReplacement`, replacement operation 64 in `OpeningMembers`, and `wait=Some("member-open.retire-input")`, with `waits_for_host=false`. Its nested member-open witness was active, and the window reset diagnostic was `window renewal loan admission is pending []` with no replacement tool-operation holders and no refusal. The wait policy maps `AwaitReplacement` to the replacement owner, which explains the fault wording.

Source path: `ShellHost/identity-document-ports/hub-port-and-document-backbone/🟦️.ts:239–275` passes native load progress through to the visible loading task. `plugin/instance/close-maintenance/maintenance-ladder/🦀️.rs:220–245` observes archive stalls and expires a live load after the ceiling. `plugin/maintenance-ladder/🦀️.rs:709–717` emits the typed fault. `plugin/maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs:53–73` classifies `AwaitReplacement` as replacement-owner wait. `plugin/maintenance-ladder/🦀️.rs:527` drives the replacement member-open operation. In `store/composition/open/operation/🦀️.rs:804–820`, `RetireInput` sets the exact stage in the diagnostic and can return pending without retained progress when the caller must yield or the original-effect loan is unavailable. `plugin/document/🔁️store-replacement-admission-and-member-drive/🦀️.rs:320–361` reports that zero-progress stage as a wait.

Renderer code does not add a competing 30-second timeout: it passes the plugin progress callback through the archive load API. The failure originated in the Rust archive stall tracker. The reason the nested retirement/original-effect step stayed empty is not resolved by read-only evidence yet; the diagnostic rules out a host-wait path and shows no tool-operation holder. The frozen rc5 and live `document-replacement` source are byte-identical (`3e0ee8ea…d2237`). At the earlier comparison, the member-open operation file differed by the archived-parent-ID handoff. RC11 source subsequently added a separate opening-demand path for witness retirement, so the earlier one-change comparison is historical and not the current full diff. The archived-parent handoff remains a relevant hypothesis, not proven causation.

A previous Pages log (`20261226T225031619Z-60143-7s3ckn`, captured in run `20261226T234924060Z-42316-60naws`) exercised a 1,660-object duplicate but reported the archive too large to save; it provides no restore evidence. No successful older Pages restore of a 1,660-object archive was found in the local browser logs.


## RC11 demand-path audit

The new RC11 demand patch addresses the diagnosed zero quote at the outer replacement boundary. `ActiveArtifactStoreReplacement::member_open_demands` now calls `MemberOpenOperation::next_open_demand` while a member is still being opened (`store-replacement-admission-and-member-drive/🦀️.rs:238–248`). During `Phase::RetireInput`, `InitialMemberStoreOpen::next_open_demand` returns `retirement_owner_demands(&self.witness, body)` rather than the hydrated member’s ordinary store demand (`store/composition/open/operation/🦀️.rs:883–887`). This matches the concrete owner passed to `retirement_owner_close` at `RetireInput` (`operation/🦀️.rs:804–820`); before this patch the outer quote could be zero while that witness still needed retirement work. No direct read of the legacy `next_release_byte_demand` or `next_depth_demand` occurs inside this `RetireInput` branch after the new quote is forwarded.

The remaining no-progress gates in that branch are distinct: `cx.should_yield()` at `operation/🦀️.rs:807`, or `cx.with_original_effect(...)` returning `None` at 809–812. The latter is the nested original-effect admission itself; `retirement_owner_close` can also return zero-progress if its own grant check is not met. `drive_member_open` batches steps only while they make retained progress and records a wait when the batch spends none (`store-replacement-admission-and-member-drive/🦀️.rs:340–361`). The RC10 diagnostic does not distinguish which of these branches remained blocked. The RC11 guest’s next exact run is needed to validate that forwarding the witness quote is sufficient; if it still stalls, the guest diagnostic should expose whether it yielded before admission, lacked the original effect, or entered close with a short release/depth grant.

No product source was edited for this audit. No browser or build was run by this agent.
