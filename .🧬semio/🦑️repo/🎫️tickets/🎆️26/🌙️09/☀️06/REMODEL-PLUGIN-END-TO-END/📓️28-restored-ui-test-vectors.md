# Restored UI test vectors

The 09:55 import scan identified missing JSON inputs for NodeGraph overlay placement, Canvas2dHost/Board2dHost/TiledMapHost window utility, and ShellHost cancellation order. Their prior bytes were not recoverable in the live source; the replacements are new language-neutral inputs derived from the tests and owning schema/behavior, not claims of exact restoration.

The graph vectors cover edge and center anchors and a valid slider. Canvas vectors switch selection to direct selection and drawing. Board vectors cover addressed and foreign surface writes. Map vectors cover selection, lasso and all authored editing tools, with an open lasso path and distinct pane coordinates. Cancellation uses the existing `cancelTypedOperation` identifier and canonical 16-digit lowercase hexadecimal operation and generation.

Validation: Node/Vitest, with a ticket-local PointerEvent test double for jsdom, passed all 94 tests across the four actual UI test files. Bun ran the actual ShellHost suite: 7 passed, including both cancellation authority cases. Python and the JS runners independently parsed the JSON. No production source changed; the UI results are jsdom tests, not a native browser rendering proof. The separate Vitest config and setup are ticket inputs; the Bun test is intentionally run through Bun rather than Vitest because it imports `bun:test`.
