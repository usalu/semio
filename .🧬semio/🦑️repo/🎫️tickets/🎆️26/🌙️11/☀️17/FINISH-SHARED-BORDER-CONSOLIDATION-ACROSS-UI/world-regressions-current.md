# World3d rig and mesh regressions

The old rest-pose fixture predated the current rig parser and variant implementation: it asserted that variants never apply and omitted malformed-rig diagnostics. Current production parses rig data, reports unreadable payloads and applies variants separately. The localized schema now owns the current accurate text; absent rig values return no notice, and fixture cases cover absent, empty, valid and malformed payloads in both languages and the bilingual fallback.

The mesh geometry identity test exposed a real inconsistency: material-only records sharing authored number arrays were rejected before identity comparison. Those arrays now share by reference, while decoded typed buffers continue to compare by value. Edge vertex IDs are also included, because cached edge geometry embeds them; otherwise a changed component mapping could retain stale geometry. The test drives actual mesh visuals and checks lease reuse and replacement, and compares decoded buffer behavior.

Verification: the broader Bun rig, mesh, component-preview, raycast and locale sweep passed 75 tests / 5,089 assertions; an additional absent-rig case then passed in a focused rerun of 20 tests. Vitest/jsdom passed 41 World3d input and timeline tests and 2 ShellHost utility-scope tests. The rig tests compare projections, poses and skinning with Three.js. No native build was run.

## Files

- [Rest-pose notice](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/📍️rest-pose/🟦️.ts)
- [Rest-pose translations](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/📍️rest-pose/🔣️.json)
- [Rest-pose fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/📍️rest-pose/🧪️cases.json)
- [Rest-pose tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/📍️rest-pose/🟦️.test.ts)
- [Mesh identity](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/📦️mesh-body/🟦️.ts)
- [Mesh identity tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/📦️mesh-body/🧪️tests/🟦️.test.ts)
