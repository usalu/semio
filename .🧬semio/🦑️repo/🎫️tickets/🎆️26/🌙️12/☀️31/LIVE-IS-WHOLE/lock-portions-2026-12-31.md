# 🔐️ Lock files in portions, 31 December 2026

Every file refuses a build with `--locked` today and fits after the correction (Cargo's answer, `relock.py`, 05:23). Only entries of our own crates are added; no outside package is added, removed or changed. Order: development workspaces first, then the artifacts, then the bridges, norm last. That order is a judgement, no measurement of use stands behind it. Compare each base with live again right before a landing.

## Portion 1, 40 files

- `✏️s/🔌️plugins/🀄️wfc/Cargo.lock`
- `✏️s/🔌️plugins/🏗️fem/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/Cargo.lock`
- `✏️s/🧑‍💻dev/🌊️flow/Cargo.lock`
- `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock`
- `✏️s/🧑‍💻dev/💡️services/Cargo.lock`
- `✏️s/🧑‍💻dev/📐️cad/Cargo.lock`
- `✏️s/🧑‍💻dev/🔱️trinity/🪆️graph/📦️packages/🦀️rust/Cargo.lock`
- `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock`
- `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`
- `🧰️framework/🛍️products/💻️os/🎚️config/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock`
- `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock`
- `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock`
- `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock`
- `✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.lock`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.lock`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock`
- `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.lock`
- `✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/Cargo.lock`
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock`
- `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/Cargo.lock`
- `✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/Cargo.lock`
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🪆️content/🧿️semio/📦️packages/🦀️rust/Cargo.lock`
- `✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/⚡️idf/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/Cargo.lock`

## Portion 2, 40 files

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🪐️space/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/Cargo.lock`
- `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/Cargo.lock`
- `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/Cargo.lock`
- `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏭️bridge/📦️packages/🦀️rust/Cargo.lock`

## Portion 3, 40 files

- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏭️bridge/📦️packages/🦀️rust/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌊️flow/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌿️vcs/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎪️demonstrator/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎬️sequence/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🏗️fem/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🏭️process/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/💠️lowpoly/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/💡️reasoning/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📐️cad/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📖️playbook/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📜️imperative/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📸️remodel/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🕸️dag/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🖍️draw/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🖨️raster/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🪵️sourcing/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock`

## Portion 4, 6 files

- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/Cargo.lock`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.lock`
- `✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🫀️catalog-documents/Cargo.lock`

## Portion 5, 11 files

No single local index could judge these; Cargo accepted them with both of the hub's indexes merged (05:33, `unjudged-locks-2026-12-31.md`). The locks of the hub, `✏️s` and glTF fit as they are.

- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock`
- `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.lock`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock`
- `✏️s/🔌️plugins/🔊️acoustic/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/Cargo.lock`

## Not in a portion

- `✏️s/🔌️plugins/🎥️shooting/🏭️bridge/Cargo.lock`: a crate was taken out of this workspace, own small stage
- `✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.lock`: a crate was taken out of this workspace, own small stage
- `✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock`: a crate was taken out of this workspace, own small stage
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/Cargo.lock`: a crate was taken out of this workspace, own small stage
