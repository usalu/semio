# Private circular-column radius and height

The R224 editor exposed only height for a private direct circular column. The dedicated real browser case was red on its missing accessible Radius control (`20261229T182016745Z-28791-3ry4yk`). The language-neutral transaction test was also red on the missing radius domain and atomic diff (`20261229T182132067Z-50439-1ans18`).

The ticket-only `ifc-round-radius-overlay.ts` exports `extrusionSource`, `appSource`, `indexSource`, `extrusion`, `app`, `index`, `pins` and `register`. A localized accessible radius field is shown only for the existing exclusively owned simple circle proof. Height and radius validate against their declared IFC domains and commit through a single `applyDiff` history event after fresh ownership, source/revision/selection and finite staged-preview checks. The new field participates in existing draft, selection, unload and locale preservation. Unchanged numeric spellings are normalized only when they still exactly match the captured input and validated numerical value; a no-op does not create an event or change source bytes. Shared, hollow, connected, nonpositive and otherwise unproved profiles remain refused. The neighbor and its profile/placement are not mutated.

Final preimage → postimage SHA-256:
- `🧪️prototype/extrusion.ts`: `82c8acdf00d87e61c8c22ffe45295ad8808f79da3436e6d428d132158d5f214e` → `a45e69c41bb5a5e4985bd692572f4f6bd7ef2a2f13057d9c1b1f75d982a9662e`
- `🧪️prototype/app.ts`: `f60dda448d794bd627cad9523d6ed7a6703fd5402a92d42db5a535cf4f64c0a4` → `94fd0be0e75deec9580cb10e617354654786f106fb3282ef3d2d047a88212094`
- `🧪️prototype/index.html`: `0891d3d9f7d2ba1b06d1682dd4eca45fae32a2ae6b4b4fd145035c121b8d0e7f` → `57dc51c27215320dbecfdaf08f2f20e1fd9f67b57702a35c15ead76dad0aba6e`

Virtual strict TypeScript passed `20261229T182844155Z-65359-9z9zz3`. Neutral schema/atomic diff/individual edits/invalid and ownership refusals passed 4 tests / 17 assertions `20261229T182441936Z-2643-sqpjcj`. An actual no-op formatting regression was established red `20261229T182758863Z-55798-e6ub9o`.

The exact virtual eight-file inventory `45e094d0a3fa69bee80c7ab19b25359e797f4b8c7aa719f5872b7bad0441c0fc` passed Chromium `20261229T182935021Z-75542-95plcx` (3 tests / 39 assertions): EN/DE draft, Keep/Discard selection, zero refusal, changed viewport, exact neighbor-preserving two-record edit, one-step undo/redo including controls, reopen, source-byte-preserving no-op, and equivalent unchanged spelling on both height-only and radius-only edits.

IfcOpenShell 0.8.4 independently loaded the actual browser download SHA-256 `fb0c0309295f64ea9feae04d1b0850fc34a97c68bf4a56c378ac6785b3f89442` (`20261229T182600054Z-23960-wu63jz`). Selected column has radius 0.3 m, height 4 m and tessellated volume 1.128514957916352 m³ (ideal 1.1309733552923256); unchanged neighbor has radius 0.3 m, height 2 m and volume 0.564257478958176 m³ (ideal 0.5654866776461628). Their rotated placement translations remain (10,20,5) and (10,24,5). The same export SHA was confirmed after final Chromium `20261229T182953692Z-79130-u96h0r`.

Tests are `ifc-round-radius.test.ts`, `ifc-round-radius-browser.test.ts`, `ifc-round-radius-fixture.ts`, and the language-neutral cases/schema. No ordinary source was changed.
