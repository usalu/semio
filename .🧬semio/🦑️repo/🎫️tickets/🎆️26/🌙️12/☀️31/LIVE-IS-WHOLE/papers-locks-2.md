- **What it changes:** 40 workspaces that refuse every build with `--locked` today, same cause as portion 1. Only entries and dependency lists of our own crates are added: 41 crates, 248 changed lists. Outside packages: 0 added, 0 removed, 0 changed in version or checksum (`lock-versions.py`).
- **Cargo's answer for each file** (`cargo metadata --locked --offline`, 31 December, by 05:23): all 40 fit; table below.
- **No sample of its own:** waived by the coordinating session on 31 December. The sample of portion 1 (epw, exit 0, 506 crates) shows that a build runs with such a lock. A lock that were still wrong would refuse as it does today.
- **Not run:** any build in these workspaces. **The cache:** by reading of the unit key a lock is not in it.

| Lock | Lines added | Cargo's answer to the new text |
|---|---|---|
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock` | 12 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock` | 19 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock` | 11 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🪐️space/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/Cargo.lock` | 32 | fits (full proposal) |
| `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock` | 12 | fits (full proposal) |
| `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock` | 13 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock` | 19 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 18 | fits (full proposal) |
