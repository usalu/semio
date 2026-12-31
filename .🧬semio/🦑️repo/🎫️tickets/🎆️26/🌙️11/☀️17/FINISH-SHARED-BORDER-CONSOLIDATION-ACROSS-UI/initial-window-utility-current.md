# Initial window utility ownership

The TS and Rust admission contracts no longer receive or inspect an app-wide tool. A newly admitted window writes its declared initial utility; a previously addressed selection or explicit null remains authoritative. React and WGPU admission callers no longer forward tool state. The shared neutral corpus includes a tool-armed app with separate existing selected and cleared windows and a new window.

Verification: 14 neutral-corpus Vitest cases passed; renderer window-action-panel suite passed 33 tests (jsdom, English/German and AJV oracle); an isolated rustc test compiled the actual Rust resolver and passed the independent selected, cleared and new window cases. This does not constitute a WGPU integration build; the controlled native lane was not used.

## Files

- [🌅️initial/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🪛️utilities/🌅️initial/🟦️.ts)
- [🌅️initial/🦀️.rs](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🪛️utilities/🌅️initial/🦀️.rs)
- [🧫️fixtures/🔣️.json](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🪛️utilities/🌅️initial/🧪️tests/🧫️fixtures/🔣️.json)
- [🪟️window-local/🟦️.test.ts](../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🪛️utilities/🌅️initial/🧪️tests/🪟️window-local/🟦️.test.ts)
- [🎮️focus-and-input/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎮️focus-and-input/🟦️.tsx)
- [🪪️window-action-panel/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪪️window-action-panel/🟦️.ts)
- [🧰️utility-laws/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧰️utility-laws/🦀️.rs)
- [🧰️window-actions-and-commands/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔲️windows/🧰️window-actions-and-commands/🦀️.rs)
- [🧩️session-and-topology/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🧩️session-and-topology/🦀️.rs)
- [🧩️session-and-topology/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🧩️session-and-topology/🦀️.rs)
