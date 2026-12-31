- **What it changes:** 40 workspaces that refuse every build with `--locked` since 31 December, 09:49. Crates of the OS store and channel were split on g1-m01 and most locks did not follow. The ten manifest lines that landed at 14:17 and 14:27 are in it too. Only entries and dependency lists of our own crates change; the count of outside packages by `lock-versions.py` stands in `🗑️generated/portion-7-versions.txt` and in the message with this order.
- **Cargo's answer for each file** (`cargo metadata --locked --offline`, 31 December, 14:43 at the latest): fits, table below. Every base was compared with live again when this stage was made.
- **No sample:** waived by the coordinating session on 31 December.
- **Not run:** any build in these workspaces. A fitting lock lets a build begin; it does not say that the code compiles.

| Lock | Lines more | Cargo's answer to the new text |
|---|---|---|
| `✏️s/🔌️plugins/📐️cad/🧩️extensions/🔥️aec-building-energy/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/📖️playbook/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.lock` | 52 | fits (full proposal) |
| `✏️s/🔌️plugins/📜️imperative/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🎮️control/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/📜️imperative/🧩️extensions/📝️text/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/📜️imperative/🧩️extensions/📣️effect/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧠️logic/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧮️math/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/📸️remodel/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🔱️trinity/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🕸️dag/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🖍️draw/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🖨️raster/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/🧱️block/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🪐️space/🏭️bridge/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🪵️sourcing/🏭️bridge/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🧱️slabs/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪟️windows/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪵️beams/Cargo.lock` | 51 | fits (full proposal) |
| `🌎️hub/🧩️compositions/📋️forms/Cargo.lock` | 65 | fits (full proposal) |
| `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.lock` | 52 | fits (full proposal) |
| `✏️s/Cargo.lock` | 2 | fits (one line) |
| `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.lock` | 145 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock` | 68 | fits (full proposal) |
| `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.lock` | 65 | fits (full proposal) |
