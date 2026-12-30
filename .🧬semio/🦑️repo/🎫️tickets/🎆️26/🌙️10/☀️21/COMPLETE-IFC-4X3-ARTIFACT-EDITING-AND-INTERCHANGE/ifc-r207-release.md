# Standalone IFC Pages R207

The checkout held eight byte-verified files, 6,499,188 bytes and inventory `707342fe3c6303a90fc23bcf035488b7ee0b84ac7447b88710dd52e3e0b7bcae`, staged December 29 at 16:26 UTC.

The viewport renders previously omitted product #752 in the unchanged official Infra-Landscaping IFC. It removes exact collinear zero-area faces and splits adjoining edges only when the resulting solid topology and authored normals can be verified. It reports a warning and leaves the original IFC bytes untouched. Authored closure, indexed appearance, ambiguous topology or normals and resource-limit cases retain the prior refusal.

- Chromium focused #752, reported the repair and downloaded all 2,348,837 source bytes unchanged. The diagnostics, indexed colors and texture workflows also passed (4 tests, 20 assertions, `20261229T162459905Z-99751-ksps2s`). The previous build had focus disabled for #752 `20261229T162230968Z-92795-hgkkpx`.
- Ordinary repair tests passed 4 groups and 802 assertions `20261229T162714185Z-7778-428l5x`. IfcOpenShell independently found about 319.57523 m² area and 91.47960 m³ volume `20261229T162317949Z-95081-5ajm4e`. [Source pins, manifold checks and timings](ifc-infra-752-repair-plan.md)
- Authentication `20261229T162459905Z-99750-emokio`, ordinary build `20261229T162540026Z-1797-qwahu6`, strict TypeScript `20261229T162540022Z-1796-ehscbe`, guarded stage `20261229T162603143Z-2954-fjio3i`, installed comparison `20261229T162603265Z-2960-kly7rl`.
