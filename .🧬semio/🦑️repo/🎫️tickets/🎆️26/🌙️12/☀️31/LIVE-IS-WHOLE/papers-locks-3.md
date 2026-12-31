- **What it changes:** 40 workspaces that refuse every build with `--locked` today, same cause as portion 1. Only entries and dependency lists of our own crates are added: 120 crates, 400 changed lists. Outside packages: 0 added, 0 removed, 0 changed in version or checksum (`lock-versions.py`).
- **Cargo's answer for each file** (`cargo metadata --locked --offline`, 31 December, by 05:23): all 40 fit; table below.
- **No sample of its own:** waived by the coordinating session on 31 December. The sample of portion 1 (epw, exit 0, 506 crates) shows that a build runs with such a lock. A lock that were still wrong would refuse as it does today.
- **Not run:** any build in these workspaces. **The cache:** by reading of the unit key a lock is not in it.

| Lock | Lines added | Cargo's answer to the new text |
|---|---|---|
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 54 | fits (full proposal) |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock` | 26 | fits (full proposal) |
| `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock` | 19 | fits (full proposal) |
| `✏️s/🔌️plugins/🌊️flow/🏭️bridge/Cargo.lock` | 30 | fits (full proposal) |
| `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock` | 81 | fits (full proposal) |
| `✏️s/🔌️plugins/🌿️vcs/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock` | 33 | fits (full proposal) |
| `✏️s/🔌️plugins/🎪️demonstrator/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/🎬️sequence/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/🏗️fem/🏭️bridge/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock` | 32 | fits (full proposal) |
| `✏️s/🔌️plugins/🏭️process/🏭️bridge/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/💠️lowpoly/🏭️bridge/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/💡️reasoning/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/📐️cad/🏭️bridge/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/📖️playbook/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/📜️imperative/🏭️bridge/Cargo.lock` | 32 | fits (full proposal) |
| `✏️s/🔌️plugins/📸️remodel/🏭️bridge/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock` | 12 | fits (full proposal) |
| `✏️s/🔌️plugins/🕸️dag/🏭️bridge/Cargo.lock` | 31 | fits (full proposal) |
| `✏️s/🔌️plugins/🖍️draw/🏭️bridge/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🖨️raster/🏭️bridge/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock` | 18 | fits (full proposal) |
| `✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.lock` | 19 | fits (full proposal) |
| `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock` | 123 | fits (full proposal) |
| `✏️s/🔌️plugins/🧱️block/🏭️bridge/Cargo.lock` | 43 | fits (proposal with switched-on optional dependencies) |
| `✏️s/🔌️plugins/🪐️space/🏭️bridge/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🪵️sourcing/🏭️bridge/Cargo.lock` | 32 | fits (full proposal) |
| `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/Cargo.lock` | 16 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.lock` | 58 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/Cargo.lock` | 62 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/Cargo.lock` | 90 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock` | 66 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/Cargo.lock` | 57 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/Cargo.lock` | 84 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.lock` | 65 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.lock` | 105 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/Cargo.lock` | 84 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` | 95 | fits (full proposal) |
