# Renderer fixture recovery

Renderer preflight 20261228T094723700Z-30748-wmv9zy reported two missing test-only imports: ShellHost program-dispatch/🧪️tests/cancel-order.json and TiledMapHost/🧪️tests/🧫️fixtures/window-utility.json. Neither exact path existed live or in accessible retained cuts. Both were created exclusively from the consumer semantics, not claimed as original bytes. Handover and xlsx confirmed no competing ownership. No runtime missing import was established by these two fixtures.

The cancellation fixture supplies cancelTypedOperation and exact 16-digit lowercase hexadecimal operation and generation IDs, as required by operationDocumentCancellationTargetV1. The actual Bun test receipt 20261228T095022036Z-56319-1nwt14 collected seven tests: six passed and valid cancellation failed because it waited behind commitHold; invalid generation correctly waited. The coordinator owns the runtime fix.

The map fixture supplies representative selection, lasso, drawing and measurement utilities, plus pointer and lasso coordinates for the existing pane and contact ownership cases. Managed Node/Vitest jsdom receipt 20261228T095109479Z-62268-kvz21t passed all 31 actual map editing tests. The direct registered Vitest launcher had failed exit 75 on sealed incoherence in receipt 20261228T095045244Z-58903-zitjys. No tests or assertions were weakened.

## Cancellation runtime

The restored baseline proved that a well-formed typed cancellation parked behind the commit it needed to cancel (`20261228T095022036Z-56319-1nwt14`). The normal program dispatch now uses the existing operation/generation parser and sends a valid cancellation without entering the commit hold, turn, or settlement gate. A malformed generation remains subject to ordinary commit ordering. The existing dispatch suite passed all 7 checks with the registered Bun runner (`20261228T095312800Z-79024-jsedzg`). The adjacent operation-settlement suite passed all 11 checks through the registered Node/Vitest runner (`20261228T095312753Z-79026-r0v59u`).
