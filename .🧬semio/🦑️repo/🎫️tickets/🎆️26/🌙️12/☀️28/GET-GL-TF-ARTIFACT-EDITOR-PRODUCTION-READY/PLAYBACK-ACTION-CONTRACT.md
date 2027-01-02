# Playback export action contract

The media window producer dispatches `EXPORT_PLAYBACK_FILE_ACTION_ID`; the renderer intercepts the same action and checks its declared playback output port. Both manifest language implementations now define the ID as `exportPlaybackFile` alongside the existing media and snapshot IDs. The TypeScript package already re-exports its definition module, and the Rust actions module publicly re-exports its utility action module.

`playback-action-contract.json` supplies neutral expected IDs. The focused Bun test checks live TypeScript exports and independently parses their literals with the TypeScript compiler API; it checks the Rust source declarations against the same fixture and validates its shape with Ajv. Before the fix it failed on the missing playback export; afterward it passed (1 test, 10 expectations). The Rust check is source-level, not a native compilation, and this test does not verify end-to-end playback export or command registration. No native build was started; the active release's older source receipt must be refreshed.

A concurrent peer introduced an identical TypeScript declaration; the duplicate was removed while retaining the peer declaration. The focused test now requires exactly one matching declaration in each language and passed again (1 test, 10 expectations).
