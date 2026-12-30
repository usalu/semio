# Layer toggle presses across delayed publication

Raster’s inspector publishes visibility, lock and related layer properties as controlled toggles. Two presses before the first publication both inverted the same stale value: the mounted red (`20261228T141034039Z-8589-qx828d`) observed `[false, false]` from an initially visible layer, instead of the intended `[false, true]`.

The shared interpreter `ToggleView` now uses the existing bounded, document-scoped `useCommitDraft` owner. It displays the latest local toggle value immediately, serializes the next press behind the preceding publication, resolves the current matching control before dispatch, and keeps the existing queue limit. Its scope includes the authored binding and row scope, so a changed layer target does not inherit the previous target’s draft. A failed or superseded dispatch uses the existing localized draft-conflict and discard labels; the affected control is disabled until the person discards the unresolved draft. This applies to both button and checkbox presentations, including Raster’s layer inspector.

Neutral cases in `🗣️Interpreter/🧪️tests/🔀️toggle-publication/🔣️.json` drive real `UiNodeView` and `UiDocumentStore` with React Testing Library, JSDOM and third-party `@testing-library/user-event`. The cases verify pointer and Space presses for both presentations, delayed publication order, refusal/discard and a changed layer while a prior result is pending. Run `20261228T141623936Z-46973-tcs97c`: 7 passed. The separate mounted color-input regression remained green, 3/3 (`20261228T141508065Z-37216-0mmuf1`).

```sh
SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en repo tools exec --light bun -- node_modules/vitest/vitest.mjs run --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/toggle-publication.vitest.config.ts --maxWorkers=1
```

Only live `🗣️Interpreter/✍️input-views/🟦️.tsx` (`ToggleView`), the new fixture/test and the ticket config/note changed. No B/Pages, browser, native build or download was used. This is mounted interpreter evidence; the real packed application and its full release suite were not rerun.

Only the reviewed ToggleView block and its mounted tests were mirrored into the frozen successor. The same seven cases passed there (20261228T141735911Z-55960-aqzvxq).
