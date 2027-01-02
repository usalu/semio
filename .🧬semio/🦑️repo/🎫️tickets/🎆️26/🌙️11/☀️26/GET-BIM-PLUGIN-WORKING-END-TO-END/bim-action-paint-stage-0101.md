# Original paint action marker stage

The separate pinned source layer adds optional `originalPaint` to the exact BrowserActor action request. Its marker copies the original mount transition and paint revision, rather than deriving a mount from the current window ID. The worker-wire already passes the action through this parser. The source layer is materialized by `bim-action-paint-stage.mjs` from the retained candidate, with a pinned source digest; it does not select or edit live source.

`bim-action-paint.schema.json` and the language-neutral vectors describe the marker. The Bun test checks those vectors against Ajv and the staged action parser, then closes and reopens the same window ID with the same revision and proves the queued original marker is rejected by the staged receiver. The parser is exercised in isolation with unrelated imports removed; this does not demonstrate a connected worker route. JSON Schema's string length counts Unicode code points, whereas the existing mount receiver and staged parser use JavaScript UTF-16 code units, so schema validation is a looser precheck for supplementary characters near the length limit. The parser and receiver enforce the same authoritative bounds.

Verified: `SEMIO_LANGUAGE=en repo tools exec --light bun -- test './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-action-paint.test.ts'` (2 tests passed).

This is transport only. The paint producer, synchronous Worker validation and reservation, close drain, and guest and layout routes still need connection. The Worker capability remains disabled, and no live integration is claimed.
