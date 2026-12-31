- **What it changes:** 40 workspaces that refuse every build with `--locked` since 31 December, 09:49. Crates of the OS store and channel were split on g1-m01 and most locks did not follow. The ten manifest lines that landed at 14:17 and 14:27 are in it too. Only entries and dependency lists of our own crates change; the count of outside packages by `lock-versions.py` stands in `🗑️generated/portion-8-versions.txt` and in the message with this order.
- **Cargo's answer for each file** (`cargo metadata --locked --offline`, 31 December, 14:43 at the latest): fits, table below. Every base was compared with live again when this stage was made.
- **Two entries of our own leave** the lock of `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence`: `semio-ui-retained-tree-canvas-content` and `-paint-content`, merged on live into `semio-ui-retained-tree-content`.
- **No sample:** waived by the coordinating session on 31 December.
- **Not run:** any build in these workspaces. A fitting lock lets a build begin; it does not say that the code compiles.

| Lock | Lines more | Cargo's answer to the new text |
|---|---|---|
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock` | 56 | fits (full proposal) |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock` | 68 | fits (full proposal) |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.lock` | 111 | fits (full proposal) |
| `✏️s/🔌️plugins/🏗️fem/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock` | 149 | fits (full proposal) |
| `✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock` | 133 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🪆️content/🧿️semio/📦️packages/🦀️rust/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock` | 65 | fits (full proposal) |
