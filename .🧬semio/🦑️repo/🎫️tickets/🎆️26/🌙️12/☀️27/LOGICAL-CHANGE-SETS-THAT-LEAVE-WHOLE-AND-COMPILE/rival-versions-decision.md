# 14 new files that exist in more than one version

27 December 2026, 06:58. All versions were read from the machines and are saved in `~/.local/share/semio/rivals-2026-12-27/<machine>/<first 12 characters of the path's sha256>`. None of the 14 is live.

**Rule:** the owner is the machine that published the file which imports it. Its version goes live; the others are kept and their authors told. For JSON files I compared the field names with the importer; no test was run.

| # | File | Owner, proposed version | Other versions | Note |
|---|---|---|---|---|
| 1 | `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎯️set-try-value/🧪️tests/🔬️addresses/🦀️.rs` | g1-m22 `6b3da717` | none | No other version left. Take it together with row 2. |
| 2 | `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎯️set-try-value/🧪️tests/🧫️fixtures/🔣️addresses.json` | g1-m22 `5bc050d6` | g1-m20 `29ea1976` | Take it together with row 1; its test needs this version. |
| 3 | `✏️s/🧑‍💻dev/🎭️variants/🏙️bim/🏗️builder/🌐️vite/📦️release.ts` | g1-m15 `80ba9ab4` | g1-m20 `37639581` | Both export the same function. Ask g1-m15 before it goes live. |
| 4 | `🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🎬️canvas/camera-receipt.json` | g1-m15 `3074e0c5` | g1-m20 `18fa62ba` |  |
| 5 | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🌐️world3d/✏️drawing-plane/🧪️tests/🔣️.json` | g1-m22 `af68ca76` | g1-m07 `c6f63d2a`, g1-m15 `1731345b`, g1-m20 `fe72e90d` | The fullest version. The versions of g1-m07, g1-m15 and g1-m20 lack fields that the importer names. |
| 6 | `🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/📏️glyph-packing-measure-and-kerning/🧪️tests/🦀️.rs` | g1-m22 `63ba3367` | g1-m02 `710057a2`, g1-m07 `326c4d3e`, g1-m11 `d13b37ee`, g1-m17 `5fbbb0d5` | Five different sets of tests. Take the owner's; the tests of the others are worth adding afterwards. |
| 7 | `🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/🖼️glyph-rasterization/🧪️tests/🦀️.rs` | g1-m22 `c1ba6f06` | g1-m02 `399082ce`, g1-m07 `552fa7d0`, g1-m11 `fcfc44ed`, g1-m17 `9621b523` | As row 6. |
| 8 | `🧰️framework/🔨️modules/🚥️boot-progress/🧪️tests/🚪️ready/🔣️.json` | g1-m07 `a3920246` | g1-m20 `c6888eb5` |  |
| 9 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔶️scope/🧪️tests/🔣️.json` | g1-m15 `a11b6479` | g1-m07 `ded4ad7a`, g1-m20 `255508cb` |  |
| 10 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🧪️tests/🔀️intent/🦀️.rs` | g1-m07 `44fe73c6` | g1-m15 `93efec56` | Two different tests. Take the owner's; g1-m15 can add its own under another name. |
| 11 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🧪️tests/♻️superseded-progress/📉️pressure.json` | g1-m03 `2edd4e56` | g1-m20 `e0c8eba2` | g1-m03 refused the read today except for this path. |
| 12 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🧪️tests/📸️revision-boundary.json` | g1-m11 `5e71c303` | g1-m20 `c6ad66f1` |  |
| 13 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🧪️tests/diagnostic.json` | g1-m22 `fd7f0f06` | g1-m20 `6d45ef4f` |  |
| 14 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🪞️snapshot-missing-module/retry-cases.json` | g1-m15 `6246fc93` | g1-m20 `88dc2cc6` |  |

**Not covered:** g1-m03 refused 13 of the 14 reads. Machines that were offline were not asked. Files written after the first list (05:34) can have further versions.
