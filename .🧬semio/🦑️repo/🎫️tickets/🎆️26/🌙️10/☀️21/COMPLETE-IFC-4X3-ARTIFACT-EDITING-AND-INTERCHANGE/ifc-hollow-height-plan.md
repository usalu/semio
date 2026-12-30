# Private hollow circular column height

The R229 inspector does not offer a height edit for an otherwise supported, privately owned upright `IfcCircleHollowProfileDef` column. The ticket-only candidate exposes the existing height transaction for this bounded case; it does not expose radius or wall thickness editing. The fixture derives from the existing round-column fixture by replacing its profile with a hollow profile. The IFC 4.3.2.0 [profile definition](https://standards.buildingsmart.org/IFC/RELEASE/IFC4_3/HTML/lexical/IfcCircleHollowProfileDef.htm) requires a positive thickness smaller than the radius.

The candidate reuses the existing direct extrusion, upright placement, exclusive profile ownership, source/revision, staged preview, cancellation and history guards. It validates the hollow dimensions, re-inspects the current snapshot before mutation, and applies only the extrusion depth. Numeric no-ops normalize the captured input without creating history. Shared or invalid profiles are refused. The existing bore geometry is used unchanged.

`ifc-hollow-height-overlay.ts` exports `extrusionSource`, `appSource`, `extrusion`, `app`, `pins`, and test-only `register`. Overlay SHA-256: `a6fa0251f6a823f8ba8337f95fdf66bfd192f7c29c16ebaf1939f63aff3c7db4`.

| Source | Exact preimage | Exact postimage |
| --- | --- | --- |
| extrusion.ts | `a45e69c41bb5a5e4985bd692572f4f6bd7ef2a2f13057d9c1b1f75d982a9662e` | `36e8fb3f85ef4ba2e59e074d3461dbd3e1c5766a20e63e153183c284590cd7e3` |
| app.ts | `53b5f174139d582ddc533ceb2e576404fbaf9a1bd0a79987bfd5792ed38308fa` | `df32a64d8447854aedc5613e38ed9d33e2ad22cf519ae7aa15a8fccbe3a15f27` |

The actual R228 baseline refused height on the visible fixture (`20261229T185419114Z-9949-1ddla1`, neutral `20261229T185419191Z-9948-5joz9w`). On the R229-pinned overlay, strict TypeScript passed `20261229T185838463Z-20293-lpu4e8`; the neutral schema, geometry, invalid bore, shared-profile and cancellation cases passed 4/11 `20261229T185856031Z-20922-mka71u`. Virtual Chromium on `🗑️generated/ifc-hollow-height-b` passed `20261229T185844465Z-20528-uznmrv`: no-op, actual 3→4 height, exact only-depth source bytes, hidden radius control, Undo and Redo. This is a focused browser test, not the full suite.

WebIFC 0.0.81 independently opened the actual browser download `aeb40af85d8de9576fa148fc561810b7b20e75dba562eda20b93f5dfc68175bc`, producing 88 triangles and volume `0.2081467103505137 m³`, agreeing with its 11-chord hollow annulus model; analytic circular volume is `0.21991148575128563 m³` (`20261229T185856053Z-20924-8oxbsb`). The input, tests and oracle are `ifc-hollow-height-fixture.ts`, `ifc-hollow-height-cases.json`, `ifc-hollow-height.schema.json`, `ifc-hollow-height.test.ts`, `ifc-hollow-height-browser.test.ts`, and `ifc-hollow-height-webifc.ts`. The source transform is ticket-only; no ordinary source or suite manifest was changed.
