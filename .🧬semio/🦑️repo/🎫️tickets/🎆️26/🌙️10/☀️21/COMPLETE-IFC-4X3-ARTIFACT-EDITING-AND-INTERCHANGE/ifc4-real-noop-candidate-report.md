# IFC4 private real no-op: R233-rebased shadow

This supersedes the earlier candidate's statement that an equivalent real creates an event. Guarded `ifc4-real-noop-overlay.ts` exports `realNoopUpdates()`, composing the real-edit shadow against ordinary R233 and preserving its quantity decimal display and global Cancel-focus branch.

After the full direct-occurrence, unit, wrapper, incoming-reference and captured-revision proof, the IFC4 owner compares admitted finite binary64 using Object.is. An identical value returns a property-scalar `unchanged: true` without changing the snapshot, revision, undo or redo; +0 and -0 differ. The worker does not record that result. The ordered EditionSession verifies that the unchanged acknowledgement retains the entire prior revision/undo/redo state and does not append it to recovery history; it rejects a claimed changed real that does not advance revision. The app does not record the unchanged command or change edit identity. The panel acknowledges completion without invoking its commit callback. A no-op real in an imported replay is rejected rather than silently changing the meaning of following Undo commands.

Existing session admission refuses any edit at the 16,384-command bound before asking the owner, including a would-be no-op. Thus a saturated session rejects rather than acknowledges it. Moving that bound safely would require a capacity-aware owner request that permits proof but forbids mutation; it is not changed here.

## Evidence

- Original owner test was red 20261229T192040226Z-73990-x8g681. The composed real owner has 8 tests / 57 assertions, including no-op preserves revision and redo, same and opposite signed zeros, prior shared/unit/stale/cancel/cross-edition refusal and original bytes (20261229T192315175Z-96374-gctxuf).
- Closed language-neutral sign/equivalence vectors pass 7 assertions (20261229T192726714Z-5554-yeueoc). Existing independent WebIFC 0.0.81 validates positive and negative zero and rounding in `ifc4-real-binary64-webifc.ts` (20261229T190057963Z-25358-m1yfm3).
- Final strict composed TypeScript passes 20261229T192502792Z-1137-h9u5kg. The exact virtual package `ifc4-real-noop-b` inventory SHA-256 is 983f55882366cb6aefd0b92cf3b1572e72cdf5208e7450e2b4228986ec2cb6bc.
- Actual Chromium no-op path: 2 tests / 21 assertions cover empty Undo/Redo, equivalent values, preserved Redo after Undo, draft save/reopen with redo, exact downloads and negative versus positive zero (20261229T192620349Z-3608-0tq8ne). The actual edit/refusal/replay browser regression passes 2 / 16 (20261229T192523708Z-1738-peieyl). WebIFC confirms actual browser download value and 24,791 other raw entities unchanged (20261229T192559918Z-2998-y9rak0).
- The historical IFC4 binary64 browser test now targets the numeric field and verifies read-only before eligibility, disclosure and exact download: 1 / 8 (20261229T192829011Z-12861-d2cpd1). R233 official IFC2x3 quantity decimal and SI unit browser case passes 1 / 10 (20261229T192523702Z-1739-7joieq). Existing cross-edition logical and label edit/history/draft regressions pass on the same package (20261229T192546835Z-2511-c8pzm0 and 20261229T192546835Z-2510-1fta0v). R233 Cancel focus is preserved by a guarded replacement confined to the separate property-commit path; the large-fixture Cancel browser case was not rerun here.

## Ordinary preimage → virtual postimage SHA-256

| Owner | Before | After |
| --- | --- | --- |
| `private_label.ts` | 723629f55fe8894ee87bf4806b57239b70c07a16c9a2b10d6d93aca299fc0b28 | deba028d869e39f7f68db7b1e36c433e8c7b7e626946d84a0e196557b82e9d11 |
| IFC4 `name-owner.ts` | 5f00008ecf63791acc4f6881ec98087adb9059f6354047fcccc3fafacec8f800 | 327d62140cdc24e01e9794874a88a80a958bfdaabb38a05e483a49d4d7c0c7ba |
| `edition-source.ts` | 8efa74edae68c4c590be9ecf801a44019f87e1c9e059d46e0139f85653676b5c | fe184f3c960bebda4e65a173759faa6227e8a3a9e6e5b42db9ea912f50a5fa01 |
| `earlier-property-scalar-ui.ts` | aa4d7f0cf9f60767ffe8ddb2d747a56b09e64cc115b802dcbf0a6c0ac55ac444 | 047017950354402de7d62c90357fb6ef933ae8f51ad83eee2fc67f0a145b506f |
| `earlier-property-panel.ts` | d74c0c063a5aef750c9684b5e5f08cb6b167b4fa6a323a48a91a673e49fa54bc | da63e806fc12705bb6f078f27a5f78318fc6eb57a429985523869980ef006ee0 |
| `edition.ts` | 9d980b6262d929c5c16f27cc86d59ddd3caf06b73209dcaf191c1460f0ecdc04 | 53c80dda9af4036c4e2b3ca9c2442177b8b25c477a2fa7198a09a363cb095c61 |
| `edition-worker.ts` | 6c52a1ee03e91cd73a6891cc19a41c62cb7e15e173250cf504ba6712aca57426 | 6132b3e1d406d0e613b834e1b72d87908d03132bc6ba8b80c535ff7b63687cf9 |
| `draft-replay.ts` | 661877cff5d33661cf7681cce37b8a6c232c614e8081ff4dce352365f52bc229 | 3dc24f043f99dbd0fc3fc1a29ca60304016e59beb85b93cfa399aa46a3234777 |
| IFC2x3 `name-owner.ts` | 4eded66495e1b90dcde4f3cafee2ed3025f97d8a6fb9a20754d0802a52fa7491 | f429d8b4068a9ef69f2ea07e830e345359efab7a5ef71ec18a11ce33ce33a92b |
| `app.ts` | f274a0823736934952f37709546cb6b90a6ffe2679bb5f6b7a87f2ba4d586238 | 6ba8981618fa5be1841dbacd3294d899f2b0a2947c05ce3686d1c00313397527 |

The release owner must perform final managed composition and full release suite. No ordinary files were changed by this candidate.
