# Selected Name retained render routing: bounded joins

These are design fragments, not a compilable patch or a visibility declaration. Production remains unchanged. The source cut has not yet been compiled. In particular neither `NameStageOwner` nor `NameBodyWork` exposes a scheduler demand method; deriving a correct quote from fixed constants alone would risk permanent yielding or unadmitted work. The exact demand/retirement contracts must be implemented and tested before wiring this sketch.

## Route ownership

Prefer a distinct Name branch within `render-work.rs::Ifc4x3RenderWork`, not a `GuidedProducer` variant using the generic `GuidedWork` cursor: `NameBodyWork` already owns `StagedBodyCursor` and `StagedBodyOutput`. Add an exclusive, paid-constructed boxed `NameRoute` slot with `owner: Option<NameStageOwner>` and `body: Option<NameBodyWork>`, plus an explicit phase. Keep the existing guided slot for template/type actions. Reject a second route or changed action; choose the branch from the donated original request before taking it. Broaden visibility of `name_cas::{name_stage_owner,name_stage_body}` and their types only to the editor parent, not a public external API.

The sequence must be driven through the original work context:

```text
receive_request: admit NameRoute allocation; owner.receive(donor, cx)
render: require doc.committed_render_operation(); bind pointer, canonical_base_revision,
        app_instance_id, original operation and view context
scan:   owner.advance(source, doc.snapshot, revision, instance, window, locale, cx)
body:   body.receive(&mut owner, cx); then body.render(source, doc.snapshot,
        revision, instance, window, locale, cx)
close:  retire the remaining route through RetainedCloneClose, including request,
        snapshot loan, RequestCopy, construction, source, cursor and output
```

The existing `Ifc4x3RenderWork::render` uses `doc.render_operation()`, which accepts noncommitted render snapshots; Name must instead require `committed_render_operation()`. Extend the render binding with the exact app instance or keep and compare a Name-specific binding each turn. The owner itself checks original binding, source loan, revision, instance, window and locale. A live committed render still does not establish that the previously displayed selection was produced by that same publication; keep the action hidden until that separate identity join is implemented and mounted.

`receive_request` is called before `render`, so request ownership must remain in the route even before a snapshot or instance is available. The route constructor and donor transfer each require their own physical admission. `demand(maximum)` needs phase-specific quotes: route/owner admission, `SourceLoan` and paid scan, request-copy demand, token construction capacity, and `StagedBodyCursor::demand` while body phase 9; quote output transfer at phase 10. Existing private child state offers no such complete method today. Likewise add `NameRoute::close_work`/demands and drive the route with `RetainedCloneClose` exactly as the existing `GuidedWork` branch does. Confirm the derive's close behavior for in-flight `RequestCopy` under cancellation, and test before relying on it.

There is a second partial-grant boundary in `NameBodyWork::render` phase 9: after cursor completion, failure to pay the separate phase transition causes the next call to re-enter `body.step`. Establish whether a completed cursor safely accepts that call; otherwise retain a paid completion marker and advance it on a later grant. Do not silently assume its terminal behavior. `copy_text` already retains completed token parts for retry in the current cut.

## Acceptance before exposure

1. Add native original-fixture tests for no grant, incremental grant, exactly one request transfer, identical-vs-distinct snapshot Arc, full same-prefix/different-suffix revision, foreign instance/window, cancellation at every owner/body phase, and paid close with no owner omitted. Force each token-part completion and phase-9 cursor completion to exhaust the turn before transition. Compare the output token bytes, four exact commit keys and localized titles against the existing neutral `name-stage-body-cases.json` and ticket retry cases.
2. Mount real `STAGED_FORM_BODY_KEY` through the registered editor render entrypoint, not a direct `NameBodyWork` call. Supply a committed render and assert a real tree, original token and resident binding; refuse an uncommitted view and changed source/instance. Verify generic template/type stages still work. Record exact Rust test execution and resource retirement.
3. Before adding the visible window action, test that the selected control's ID, preimage, full publication revision and instance remain joined through activation; changed selection/frontier must refuse and preserve draft. Run actual native action/intent dispatch, injection, success/undo and stale/foreign/deleted/duplicate/cancellation cases, then actual bilingual keyboard browser acceptance and independent exported IFC comparison.

No native or neutral tests were executed in this audit. If private demand APIs or retirement behavior do not support the above bounded route after compilation, first extend those owner APIs; allocating an unfunded replacement or duplicating the cursor is not an acceptable shortcut.
