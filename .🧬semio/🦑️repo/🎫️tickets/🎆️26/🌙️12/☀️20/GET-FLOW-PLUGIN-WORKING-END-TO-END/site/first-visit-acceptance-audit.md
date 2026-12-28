# First-visit acceptance audit

Every fresh-profile candidate case opens `?example=demo` (`flow-acceptance.ts:93–96,738–759,785–801`). The one no-example visit at lines 667–673 happens after archive import and local save in that browser context. Thus the real candidate gate does not prove that the ordinary public URL works on a first visit with empty local storage.

Minimal improvement: in each language, open a fresh independent context at the receipt-pinned candidate root with `example` absent, attach the same request and error watchers, wait for the real Flow editor, then create and evaluate one small node through the UI. Keep this as a real candidate case; a fixture does not establish first-launch behavior. Existing screenshot capture is diagnostic and intentionally not a pixel assertion. No build was run.

The dispatcher at lines 901–904 correctly rejects locale and case filters in candidate mode.

## Current candidate gate, 12:31 UTC

The current first-visit case uses a fresh context without the demo query, inserts and edits a primitive, and verifies its evaluated output. Page errors and same-origin request failures are checked before the screenshot-bound proof. Separate engine smokes do not prove full candidate worker and session integration. No additional concrete prerequisite gap was established in this bounded review; complete component closure and the real candidate remain pending. No build was started.

## Current source selector recheck

Graph focused-node and outline selectors match current NodeGraph source; its keymap fixture declares f search, and the primitive extension declares number with value input and number output. No new concrete mismatch was established in this bounded source review. It does not prove browser startup or extension loading. No browser or compiler was launched.
