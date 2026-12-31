- **What it changes:** 18 workspaces that refuse every build with `--locked` since 31 December, 09:49. Crates of the OS store and channel were split on g1-m01 and most locks did not follow. The ten manifest lines that landed at 14:17 and 14:27 are in it too. Only entries and dependency lists of our own crates change; the count of outside packages by `lock-versions.py` stands in `🗑️generated/portion-10-versions.txt` and in the message with this order.
- **Cargo's answer for each file** (`cargo metadata --locked --offline`, 31 December, 14:43 at the latest): fits, table below. Every base was compared with live again when this stage was made.
- **No sample:** waived by the coordinating session on 31 December.
- **Not run:** any build in these workspaces. A fitting lock lets a build begin; it does not say that the code compiles.

| Lock | Lines more | Cargo's answer to the new text |
|---|---|---|
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock` | 52 | fits (full proposal) |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🧱️block/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/Cargo.lock` | 54 | fits (full proposal) |
| `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/Cargo.lock` | 55 | fits (full proposal) |
| `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🪐️space/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🪐️space/🫀️catalog-documents/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/Cargo.lock` | 117 | fits (full proposal) |
| `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/Cargo.lock` | 159 | fits (full proposal) |
| `✏️s/🧑‍💻dev/🌊️flow/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock` | 67 | fits (full proposal) |
| `✏️s/🧑‍💻dev/💡️services/Cargo.lock` | 67 | fits (full proposal) |
| `✏️s/🧑‍💻dev/📐️cad/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🧑‍💻dev/🔱️trinity/🪆️graph/📦️packages/🦀️rust/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock` | 71 | fits (full proposal) |
| `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock` | 25 | fits (full proposal) |
