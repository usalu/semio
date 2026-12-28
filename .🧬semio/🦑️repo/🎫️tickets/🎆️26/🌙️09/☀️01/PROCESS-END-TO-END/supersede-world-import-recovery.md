# Supersede and World3d import recovery

The missing supersede `owner.ts` was restored exclusively from authenticated g1-m15 at `198c0b62d825c2691858e26303037eb41a116e107917ac820a22181a2aec1545`. Ten other checked peers lacked it. The live scope importer differs from the m15 copy only in separate gesture barrier paths; both owner imports and their usage blocks match, and adjacent live owner types fit the candidate. A full scope import then revealed a separate missing `retirementSkipPersistenceV1` export. The exact existing function from matching g1-m01/m02/m15/m21 was restored surgically: the four owners agree at `b6587298b93af87bd90d456e5c0ee9131803e74ab4da6dc6920d02f4bce745e0`, and their only difference from the live owner before repair was this function. The m21 scope consumer matched live. The full scope Bun import passed `20261228T152802106Z-86742-5q19lz`.

World3d trace now explicitly reexports `toolRunTraceDataAttributes` and `TOOL_RUN_PROVISIONAL_PAINT` from the existing shared trace owner; the authenticated m02 implementation reexports that same shared module. Current newer World3d trace implementation remains intact. Full World3dHost Bun import passed `20261228T152907873Z-90059-i8kk2b`.

Imports prove module resolution and named exports, not browser behavior. No build was run.
