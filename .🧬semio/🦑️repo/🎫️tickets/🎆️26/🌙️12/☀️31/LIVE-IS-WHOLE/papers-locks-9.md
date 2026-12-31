- **What it changes:** 40 workspaces that refuse every build with `--locked` since 31 December, 09:49. Crates of the OS store and channel were split on g1-m01 and most locks did not follow. The ten manifest lines that landed at 14:17 and 14:27 are in it too. Only entries and dependency lists of our own crates change; the count of outside packages by `lock-versions.py` stands in `🗑️generated/portion-9-versions.txt` and in the message with this order.
- **Cargo's answer for each file** (`cargo metadata --locked --offline`, 31 December, 14:43 at the latest): fits, table below. Every base was compared with live again when this stage was made.
- **No sample:** waived by the coordinating session on 31 December.
- **Not run:** any build in these workspaces. A fitting lock lets a build begin; it does not say that the code compiles.

| Lock | Lines more | Cargo's answer to the new text |
|---|---|---|
| `✏️s/🔌️plugins/🗄️stdio/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/⚡️idf/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock` | 52 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/Cargo.lock` | 51 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/Cargo.lock` | 135 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/Cargo.lock` | 3 | fits (one line) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/🧩️puzzle/Cargo.lock` | 60 | fits (full proposal) |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock` | 51 | fits (full proposal) |
