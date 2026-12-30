# Shared UI and renderer relative-import audit

The retained lane receipt was `sha256:d9dd2edb361d03b162ee64653d869a9a9d6c9edc892b8dc97a43252347356e41` at scan time. The TypeScript preprocessor scanned 3284 live and 3280 snapshot TS/JS files under shared UI and OS renderer source, excluding package mirrors, generated directories and node_modules. This is a conservative static scan of literal imports, not a proof of target reachability or type correctness.

## Missing in both live and snapshot

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⏱️command-stall/🟦️.ts:6` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⏱️command-stall/localized.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⏱️hop-trace/🟦️.ts:11` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⏱️hop-trace/🧫️timeline.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎯️requested-utility/🟦️.ts:10` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎯️requested-utility/lifetime.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️block-list-presentation/🟦️.tsx:1` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️block-list-presentation/viewport.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/held-controls.test.tsx:3` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/control-owners.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/held-controls.test.tsx:8` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/menu-owners.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/held-controls.test.tsx:7` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/menu-shortcuts.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️spawned-program/🧪️tests/document-owner.test.ts:5` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️spawned-program/🧪️tests/🧫️fixtures/library-attachment.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧭️navigator-camera/🟦️.tsx:3` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧭️navigator-camera/held-owner.json`

## Missing only in the retained snapshot

- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📐️Layout/🧪️tests/🧩️component/mobile-overflow.test.ts:9` → `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📐️Layout/🧪️tests/🧩️component/mobile-overflow.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/🟦️.test.tsx:3` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🧪️tests/🧫️fixtures/viewport-owner.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/👆️touch/🟦️.tsx:6` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🧪️tests/🧫️fixtures/viewport-owner.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🧪️tests/🖱️selection-focus/🟦️.tsx:51` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🧪️tests/🖱️selection-focus/layer-choice.json`

## Missing only in the live scan

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🔤️type-ahead/🟦️.tsx:4` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪢️editor-controls/controls.json`

Paths are recorded at scan time in a shared, changing worktree. Snapshot-only Layout mobile-overflow is already assigned; live-only paths may reflect new imports or restored files. These are source test fixtures, not generated worker imports. Ownership is split across workers; do not generate placeholder data or suppress missing test dependencies.

The exact receipt should be rechecked before comparing the lane again. Script: `🧪️shared-relative-imports.mjs`; raw reports are under `🗑️generated/28`.

## Fixture restoration

The four engine fixtures `⏱️hop-trace/🧫️timeline.json`, `⏱️command-stall/localized.json`, `🧩️block-list-presentation/viewport.json`, and `🎯️requested-utility/lifetime.json` were absent from HEAD and checked retained lane paths. They were reconstructed from their current consumer contracts with meaningful enabled/disabled, localized formatting, held input and retirement traces. Their original four Vitest suites were first red on missing imports and then passed 47 tests. Independent `🧪️engine-fixture-oracle.mjs` validated the neutral data using Ajv, SQLite and Intl. The remaining list above is the initial scan and must be rechecked against the shared live tree before retry.
