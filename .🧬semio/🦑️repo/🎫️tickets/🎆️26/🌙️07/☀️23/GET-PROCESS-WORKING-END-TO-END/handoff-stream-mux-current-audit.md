# Handoff Stream Multiplexer Contract Verification

Verified 2026-12-03 18:18 CET. The repository Vitest runner used the existing ticket test configuration with the single Stream Multiplexer contract file selected. It exited zero with all 83 tests passing. The selected file's SHA-256 was `545a0c5533745660fcd5ba8a9582f75aa30d43e3bc144a8b227c6898e83c5fe4`.

The passing contract includes the handoff's two link-lifetime regressions. It keeps a link across a heartbeat delay caused by a stalled page and keeps a still-connecting link when its idle timer expires. The contract also uses independent Ajv validation and language-neutral frame fixtures to check protocol inputs and output. No browser or mounted Hub ran in this check. The real authenticated reconnection and browser scenario receipts remain required.
