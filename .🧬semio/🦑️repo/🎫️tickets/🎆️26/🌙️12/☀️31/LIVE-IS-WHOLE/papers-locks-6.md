- **What it changes:** 40 workspaces that refuse every build with `--locked` since 31 December, 09:49. Crates of the OS store and channel were split on g1-m01 and most locks did not follow. The ten manifest lines that landed at 14:17 and 14:27 are in it too. Only entries and dependency lists of our own crates change; the count of outside packages by `lock-versions.py` stands in `🗑️generated/portion-6-versions.txt` and in the message with this order.
- **Cargo's answer for each file** (`cargo metadata --locked --offline`, 31 December, 14:43 at the latest): fits, table below. Every base was compared with live again when this stage was made.
- **No sample:** waived by the coordinating session on 31 December.
- **Not run:** any build in these workspaces. A fitting lock lets a build begin; it does not say that the code compiles.

| Lock | Lines more | Cargo's answer to the new text |
|---|---|---|
| `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock` | 68 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock` | 52 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🌿️vcs/🏭️bridge/Cargo.lock` | 68 | fits (full proposal) |
| `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🎥️shooting/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🎪️demonstrator/🏭️bridge/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/🎬️sequence/🏭️bridge/Cargo.lock` | 68 | fits (full proposal) |
| `✏️s/🔌️plugins/🏗️fem/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/🏭️process/🏭️bridge/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/Cargo.lock` | 52 | fits (full proposal) |
| `✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/Cargo.lock` | 52 | fits (full proposal) |
| `✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/Cargo.lock` | 52 | fits (full proposal) |
| `✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/Cargo.lock` | 52 | fits (full proposal) |
| `✏️s/🔌️plugins/💠️lowpoly/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/💡️reasoning/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/📐️cad/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/📐️cad/🧩️extensions/🏛️aec-building-structure/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/📐️cad/🧩️extensions/📐️spatial-shape/Cargo.lock` | 51 | fits (full proposal) |
