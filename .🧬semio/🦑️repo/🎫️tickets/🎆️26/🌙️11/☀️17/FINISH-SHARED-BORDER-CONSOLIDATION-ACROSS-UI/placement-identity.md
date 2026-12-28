# Placement identity, window traces and popover edges

## Concurrent catalogue drops

The [drop handler](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/👆️pointer-and-drop/🔸️handle-pointer-up/🟦️.ts) issues a fresh UUID for each placement. The [retained Puzzle editor](../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/🗂️document/➕️add-object-kind-work/🦀️.rs) validates the canonical version-four form and uses it as the created object ID. Non-drag commands such as the Add Object form can omit the placement ID. Their identity is still assigned by the editor. The existing object mutation rejects duplicate IDs.

The [per-pane store](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🎊️instance-celebration/🟦️.ts) matches that exact ID when a projection arrives. It supports concurrent drops in either order. Unrelated additions do not consume pending entries. A pending highlight expires after 30 seconds or on retirement. That limit affects visual feedback only. A slower command can still complete without displaying a highlight. The browser uses the platform randomUUID API.

The [portable examples](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/🗂️catalogue-receipts/🔣️.json) are consumed by the [Vitest cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🎊️instance-celebration/🧪️tests/🟦️.test.tsx) and [Rust editor tests](../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️panels/🎯️scope-and-utility-laws/🦀️.rs). Python UUID parsing independently verified the valid and invalid examples. The [pointer fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🟠️catalogue-drop/ownership.json) covers another shell and release from another pointer. This extends [catalogue ownership](drop-receipts.md).

## Mounted traces

The [shared trace store](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏯️tool-run-trace/🟦️.tsx) now changes with the shell, document and window. A replacement gets a separate cursor publisher. Late reports from a previous mount cannot advance the current window. Retiring a document releases its cursor even before the component unmounts. The [mounted cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏯️tool-run-trace/🧪️tests/🟦️.test.tsx) reproduced both stale records and stale publishers before the fix.

## Shared edges

The [native popover preset](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🖼️presentation/🪟️overlay/🦀️.rs) used a four-pixel gap where the [browser component](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗨️Popover/🟦️.tsx) was flush. The [shared placement cases](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📍️overlay-placement/🔣️.json) now identify the default explicitly. The Rust test checks equality with the preset and the browser mounts a popover without supplying an offset. Explicit offsets and detached explanatory tooltips remain available. A scan of remaining gap classes in editor components found spacing within labels, shortcuts, indicators and descriptions. The Hub lists remain candidates for bounded scrolling and keyboard navigation.

## Checks

- Focused World cases passed 90 tests. Trace cases passed 16 tests. Popover, dialog and window chrome cases passed 119 tests. Wider editor and renderer runs passed 563 and 982 tests respectively. Suites overlap. The test harness printed React act, Three.js and jsdom rendering warnings.
- The selected TypeScript check reported zero diagnostics across 64 roots. The trace browser check passed at device pixel ratios 1, 1.5 and 2.
- The native path-default regression passed one test with 18 filtered. The native window navigation run stopped on a stale Cargo lockfile and was retried offline. The shared lockfile changed while that retry was queued. Six native runs remain pending, including the new placement and overlay checks. No native end-to-end pass or cross-platform pass is inferred from browser tests.
