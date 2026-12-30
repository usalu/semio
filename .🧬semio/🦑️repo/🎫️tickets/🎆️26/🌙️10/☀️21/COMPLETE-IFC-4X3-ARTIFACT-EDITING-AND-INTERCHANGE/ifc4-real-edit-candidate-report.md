# IFC4 private unitless IFCREAL editing: ticket-only candidate

The real retained IFC4 Nakagin occurrence #16976 owns relation #25316, property set #25315 and property #25317 (IFCREAL(90.), Unit $). The owner had no real edit path; its initial test was red 20261229T190546364Z-34469-4nx4cl. Existing binary64-only source formatting necessarily canonicalizes edited spelling: a request mathematically equal to `9.10E1` writes `91.` (red 20261229T190452039Z-32696-jshibw). The release contract accepts that canonical edited spelling; it requires byte-exact original source after full Undo and byte-identical edited export after Redo.

`ifc4-real-edit-integration.ts` exports guarded `realIntegrationUpdates()`; it composes the owner/export transform in `ifc4-real-edit-owner-overlay.ts` with panel, typed-value parsing, edition worker/session, draft replay and IFC2x3 refusal. It changes no ordinary source. The virtual candidate supports a simple unitless IFC4 IFCREAL on a proven private direct occurrence only. Its existing full owner scan proves exact selection and revision, a unique relationship and incoming set/property references, catalog types, a simple typed wrapper, and unset IFCUNIT. Source events change the IFC4 IR before export; the retained exporter formats the admitted finite binary64 using the existing STEP writer. Original lexical input is not preserved for a changed value. Input is bounded to 128 characters, ASCII signed decimal with required leading digit and optional decimal/exponent, finite binary64, and rejects nonzero underflow to zero; negative zero and subnormals round-trip. Canonically equivalent input still creates an owner history event, but unchanged export remains byte-exact.

A test-first cross-edition guard caught the first shadow incorrectly accepting a forged kind-real command against an IFC2x3 integer. The final candidate explicitly rejects real commands in the IFC2x3 owner before proof and mutation. This preserves current IFC2x3 semantics; it does not implement IFC2x3 real editing.

## Evidence

- Final owner/integration tests: 8 tests / 47 assertions, 20261229T191649248Z-53703-96jgoq. Coverage includes actual IR edit/undo/redo, finite grammar and underflow/overflow, explicit unit and shared-reference refusals, revision change or cancellation during proof, negative zero round trip, forged IFC2x3 real command and equivalent-value byte preservation.
- Neutral closed schema and vector `ifc4-real-edit.schema.json` / `ifc4-real-edit-cases.json` pass 12 assertions, 20261229T191819324Z-61454-8e0wxa.
- Composed strict TypeScript passes 20261229T191544117Z-52030-n07wzt.
- Final virtual package `🗑️generated/ifc4-real-edit-b` inventory SHA-256 0de9834e0c79de50d97f1da25c48ff124d8ecad5bacc1b0d3a2da5b54e63aa98. Chromium runs the original fixture through actual worker, English edit `9.10E1`, invalid overflow refusal, source export, Undo, Redo, local draft save/reopen and Undo; shared property refusal; German edit and equivalent-value original-byte preservation: 3 tests / 21 assertions, 20261229T191842672Z-64287-q8ckjo.
- Independent WebIFC 0.0.81 reads the actual browser download as IFCREAL 91 with its original direct ownership and null Unit, comparing all 24,791 other raw entities unchanged; download SHA-256 37fe0ecc38ac5465ba1f52e35f0bbe057c63e628c44ad304546ab2539245d77f (20261229T191725366Z-54865-6vwsfh).
- R232 actual IFC2x3 fixture shows mm, m², m³ and unchanged download (20261229T191725371Z-54864-gzd6ez). Existing IFC4/IFC2x3 logical-edit/history/draft and private-label browser regressions pass on the same candidate (20261229T191748366Z-57518-8vwgp4 and 20261229T191748365Z-57517-45eeb2).

## Exact ordinary-source preimage → virtual postimage SHA-256

| Owner | Before | After |
| --- | --- | --- |
| `🔎️details/✏️edit/private_label.ts` | 723629f55fe8894ee87bf4806b57239b70c07a16c9a2b10d6d93aca299fc0b28 | deba028d869e39f7f68db7b1e36c433e8c7b7e626946d84a0e196557b82e9d11 |
| IFC4 `🚪️io/name-owner.ts` | 5f00008ecf63791acc4f6881ec98087adb9059f6354047fcccc3fafacec8f800 | ac151825b2c25a5ecb53b3cba95ec81c22a0d70d6c07d93f51a707a949d82659 |
| `edition-source.ts` | 8efa74edae68c4c590be9ecf801a44019f87e1c9e059d46e0139f85653676b5c | fe184f3c960bebda4e65a173759faa6227e8a3a9e6e5b42db9ea912f50a5fa01 |
| `earlier-property-scalar-ui.ts` | aa4d7f0cf9f60767ffe8ddb2d747a56b09e64cc115b802dcbf0a6c0ac55ac444 | 047017950354402de7d62c90357fb6ef933ae8f51ad83eee2fc67f0a145b506f |
| `earlier-property-panel.ts` | b4c756342e34b75772d5319dafb06e07837006d2ebf0d07c1de7ff11a68559d4 | f2c92543346f70915115e797eab8c0df8a4c1cf7367041e45772dc1b22c3236c |
| `edition.ts` | 9d980b6262d929c5c16f27cc86d59ddd3caf06b73209dcaf191c1460f0ecdc04 | df30697b9f73cf6b1f27b385eba2c732f67754e7bb34372b8bb6f9f70c7d0c87 |
| `edition-worker.ts` | 6c52a1ee03e91cd73a6891cc19a41c62cb7e15e173250cf504ba6712aca57426 | 84c8ba3c892951204c7044fea4c49661194bab91c37811aa7dd65eb27f0c9647 |
| `draft-replay.ts` | 661877cff5d33661cf7681cce37b8a6c232c614e8081ff4dce352365f52bc229 | 3dc24f043f99dbd0fc3fc1a29ca60304016e59beb85b93cfa399aa46a3234777 |
| IFC2x3 `🚪️io/🪟️details/name-owner.ts` | 4eded66495e1b90dcde4f3cafee2ed3025f97d8a6fb9a20754d0802a52fa7491 | f429d8b4068a9ef69f2ea07e830e345359efab7a5ef71ec18a11ce33ce33a92b |

The release owner must recompose against current source and run the complete managed suite; browser output here is a scoped candidate, not promotion. Retained source UTF-8/byte correspondence remains checked by the existing splicer. A broader IFC4 real measure family, unit-bearing real edits and exact user-entered edited spelling are outside this bounded slice.
