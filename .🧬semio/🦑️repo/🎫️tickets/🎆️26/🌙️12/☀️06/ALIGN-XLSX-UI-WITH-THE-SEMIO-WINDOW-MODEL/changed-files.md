# Changed Files: ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL

Built from the ticket reports (`*.md`) and `📓️progress.md`. Every repo path below was checked with a filesystem lookup; none is missing. Paths are repo-relative to `/Users/ueli/Documents/semio`. Abbreviated report paths were resolved by search. This file is read-only inventory: nothing was built, tested or committed for it.

Totals: 203 repo files changed or added, 52 ticket files to keep, 92 ticket files to delete, 347 files in the close list.

## XLSX plugin

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs`: XLSX base editor: installs tools and commands, Details and Source layout, render_editor_navigator call
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🦀️.rs`: XLSX base edit mode: selectCells and arrayFormula tools, layout with Details and Source tabs
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs`: Grid window: set-cell, set-array-formula and create-array-formula as app commands, array line only with arrayFormula, cell Select scope
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🧫️fixtures/🧮️array-selection/🔣️.json`: New language-neutral fixture for picked ranges and array engagements
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🧫️fixtures/🧮️array-selection/🐍️.py`: New openpyxl oracle for the array selection fixture
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🦀️.rs`: selected_range builds the picked range (B2, B2:B4) from cell ids
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🔬️unit/🦀️.rs`: Unit tests adapted to cell commands (lookup, combined range formula refused)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/worksheet-selection.json`: cellCommands added, the three cell commands removed from gridActions
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎮️commands/workbook.rs`: rename-worksheet reads value (inline commit) instead of newName
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🧫️fixtures/workbook-commands.json`: newName renamed to value
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs`: Registers the new shell_commands harness module (lines 869-870)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️shell-commands/🦀️.rs`: New shell harness and laws: palette and navigator press settle, press within 2 times palette plus 3 turns
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🧪️tests/🔬️edit-rules-laws/🦀️.rs`: Cell commands exist once on the editors, never on a window kind
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🧪️tests/🔬️clipboard-laws/🦀️.rs`: Command args checked, cell commands hidden from the palette
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust/Cargo.toml`: Dev-dependencies semio-framework and semio-plugin-reactor-jobs for the shell harness
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🦀️.rs`: Declares the lifecycle module
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🔁️lifecycle.rs`: New: worksheet add, rename, move and remove plan, labels and default names
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🪟️windows.rs`: Navigator rows with inline rename, up and down, remove and add; layout takes Details kinds as tabs
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🎛️control.rs`: ViewerPinCommand declares typed-command job ids (fixes office startup panic)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/📦️packages/🦀️rust/Cargo.toml`: Dev-dependency semio-os-store-one-item for the lib tests
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🦀️.rs`: Viewer default layout call uses the Details-kinds signature
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🦀️.rs`: Viewer view mode layout call with no Details kinds
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/✏️editor/🦀️.rs`: Strict editor registers the grid as Base does, Details and Source layout, render_editor_navigator call
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/✏️editor/🎭️modes/✏️edit/🦀️.rs`: Strict edit mode takes Base tool refs and layout with Details and Source
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/👁️viewer/🦀️.rs`: Strict viewer default layout call uses the Details-kinds signature
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/👁️viewer/🎭️modes/👁️view/🦀️.rs`: Strict viewer view mode layout call with no Details kinds
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/✏️editor/🦀️.rs`: Transitional editor registers the grid as Base does, Details and Source layout, render_editor_navigator call
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/✏️editor/🎭️modes/✏️edit/🦀️.rs`: Transitional edit mode takes Base tool refs and layout with Details and Source
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/✏️editor/🧪️tests/🔬️media-in/🦀️.rs`: Harness loads the document and dumps the save for the natural media save law
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/👁️viewer/🦀️.rs`: Transitional viewer default layout call uses the Details-kinds signature
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/👁️viewer/🎭️modes/👁️view/🦀️.rs`: Transitional viewer view mode layout call with no Details kinds

## Stdio contract and registry

- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🦀️.rs`: Re-exports stable_addressed_cell_args and the Details and Source constants and functions
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🪟️window-kit/🦀️.rs`: stable_addressed_table_window_kind replaced by stable_addressed_cell_args
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🦀️.rs`: Details and Source constants, SOURCE_DRAFT_ID replaces SOURCE_ID and SOURCE_ROW_ID
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🌲️detail-tree-and-window/🦀️.rs`: Source section removed from the tree, snapshot_source_window_definition, Details and Source as tabs of one stack
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🧪️tests/🔬️unit/🪟️window-kind-laws/🦀️.rs`: Laws for two window kinds, Source apply and discard, default stack tabs
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🧪️tests/🧫️fixtures/🪟️window-kinds/🔣️.json`: New language-neutral fixture for Details and Source
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🧪️tests/🧫️fixtures/🪟️window-kinds/🐍️independent-check.py`: New independent XML check (standard library only)
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧪️tests/🎟️details-arena-headroom/🦀️.rs`: Opens the UI arena fixture and drains renders after the last assertion
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧪️tests/📊️table-arena-headroom/🦀️.rs`: Same arena handling, plus the mounted_policy field in the initializer
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/tests.rs`: IFC 4x3 tests assert the Source kind and layout
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf14/🦀️.rs`: PDF 1.4 hand-built details stack holds Details and Source as tabs
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf17/🦀️.rs`: PDF 1.7 hand-built details stack holds Details and Source as tabs
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/🏅️standards/🔖️1.0/🪆️subsets/🎩️header/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/🏅️standards/🔖️5/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/🏅️standards/🔖️energyplus/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🌐️iso21320/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/9️⃣89a/🪆️subsets/🧱️base/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🔬️tiny/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🔰️basic/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🏢️cobie/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🤝️cv20/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧮️sav/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/1️⃣cc1/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/2️⃣cc2/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/3️⃣cc3/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/4️⃣cc4/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/5️⃣cc5/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/6️⃣cc6/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🏅️standards/🔖️8.0/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🏅️standards/🔖️ecma-376/🪆️subsets/📏️strict/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🏅️standards/🔖️ecma-376/🪆️subsets/🔄️transitional/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/✅️valid/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/🏅️standards/🔖️ascii/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/4️⃣ac1018/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/🏅️standards/🔖️r12/🪆️subsets/📰️header/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧾️document/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/🏅️standards/🔖️1.0/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🏅️standards/🔖️rfc8259/🪆️subsets/🛜️i-json/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🏅️standards/🔖️rfc8259/🪆️subsets/🧱️base/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🌊️flow/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎞️animation/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎬️video/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🏛️model/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📊️table/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📐️cad/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📑️document/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📦️object/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔊️audio/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔤️text/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧰️kit/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🦀️.rs`: Registers the Source window kind and its body dispatch (Details and Source split)

## Framework job

- `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs`: TurnFloor and TurnReserve: reserve_turn_floor and release_turn_reserve replace the retained item reserve, retained_items_held_back, gate-name trace
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🪟️facade/🦀️.rs`: Re-exports the turn reserve API
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs`: original_receiving_step_items, named receiving exits, exit trace with body split
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️tests/🛟️turn-reserve/🦀️.rs`: New law: earlier phase keeps items and the payload page under the reserve
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️tests/🛟️turn-reserve/🔣️.json`: New fixture for the turn reserve cases
- `🧰️framework/🔨️modules/🧵️job/⏱️context/📦️packages/🦀️rust/Cargo.toml`: Registers the original-turn-reserve test
- `🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/📦️stock/🎟️scope/🦀️.rs`: Soft quote clamped to what a held scope can fund instead of refusing
- `🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🧪️tests/🎟️scope-quote/🦀️.rs`: New law with the live receiving numbers
- `🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🧪️tests/🎟️scope-quote/🔣️.json`: Fixture for soft quote cases
- `🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🧪️tests/🎟️scope-quote/🐍️.py`: sqlite oracle for fundable items
- `🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🦀️.rs`: CommitPolicy::for_verb rebases noteShellCommand, setHistoryCommandFilter and recordTutorial on the live root
- `🧰️framework/🔨️modules/🧵️job/♻️retirement/🎟️context/🧪️tests/🎟️work/🦀️.rs`: Close-denial tests: cold plain owner closes whole, partial owner keeps minimum steps
- `🧰️framework/🔨️modules/🧵️job/♻️retirement/🎟️context/🧪️tests/🎟️work/🔣️.json`: coldPlainOwnerCloseSteps and partialOwnerMinimumCloseSteps
- `🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🧭️value-cursor/🦀️.rs`: stack_bytes_for_depth and depth_for_release size the value stack to the release bytes
- `🧰️framework/🔨️modules/🎒️pack/🌱️intrinsic/🎮️retained/🦀️.rs`: limits_releasable_within narrows pack limits to the release share

## Framework reactor and plugin

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs`: Turn reserve taken before command ingress and released before the continuation
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/📥️receiving/🦀️.rs`: advance_intents repeats progressing steps inside the quiet slice
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🦀️.rs`: intent_step_repeats predicate
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🔣️.json`: Fixture rows for the intent repeat predicate
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🧪️tests/🦀️.rs`: Law: a retained intent step repeats only while it progresses quietly
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`: plugin_typed_operation_turn_reserve
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs`: ingress_pack_limits parses under the turn release share
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏇️mounted-owner/🦀️.rs`: turn_release_share, half the per-turn release ceiling
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏇️mounted-owner/🧪️tests/🔬️rust-package-commands/🟦️.ts`: Validates SEMIO_MOUNTED_OWNER_CONTEXT_RESULTS with the other two variables
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`: Typed operation diagnostic appends the silent gate text and detail
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs`: Alias retirement loop fails typed instead of spinning when a step spends nothing
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs`: Law: pending command page and admitted continuation both progress under the interactive grant
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🔣️.json`: Fixture for that law
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🧩️app/🏗️try-build-definition/🦀️.rs`: Stops compiling tool keys into global setActiveTool keybindings
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-app-builder/📋️clipboard-history-panel-actions-and-tools/🦀️.rs`: Builder test: setActiveTool injected without app keybindings, tool keeps keys

## Framework UI Tree

- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🗜️value-controls/🟦️.ts`: New rule: captions collapse to icons when inputs would drop below 48 px
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🗜️value-controls/🪝️fit/🟦️.ts`: New hook measures the value column and stamps data-captions
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🍃️item/🟦️.tsx`: Value column ref and fit hook call
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🎨️chrome/🟦️.tsx`: Input minimum width and icon-only chrome
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔳️ButtonGroup/🟦️.tsx`: Buttons keep aria-label and title in the value column
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🗜️tree-value-controls/🦀️.rs`: New WGPU rule, same as React
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📐️flex/🧮️flex-tree/🦀️.rs`: FlexTree::collapse_to_icon
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📌️mounted_layout/📐️text-admission-and-measure-steps/🦀️.rs`: collapse_tree_value_captions before measuring
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/🎨️node-painting-with-driver/🎛️control-nodes/🦀️.rs`: Button paints icon-only when its solved width is the icon cell
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🦀️.rs`: Registers the tree value controls module
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/🦀️.rs`: Mounts the tree value controls law
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🖌️render/🟦️.ts`: queryByRole added to UiTestRenderResult
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🗜️tree-value-controls/🟦️.ts`: New React law for the shared fixture
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🗜️tree-value-controls/🦀️.rs`: New Rust law for the shared fixture
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🗜️tree-value-controls/🔣️.json`: New shared fixture, 9 cases

## OS renderer and shell TS

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts`: resolveToolShortcutIdV1 and toolShortcutBlockedByFocus
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`: Mode-scoped tool shortcuts dispatch setActiveTool
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🛠️tool-shortcuts/🔣️.json`: Shared tool shortcut fixture
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🛠️tool-shortcuts/🟦️.ts`: Fixture-driven tool shortcut suite
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`: Registers the tool-shortcuts suite
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/📜️script.ts`: tool-shortcuts-check script entry
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx`: Readers typed as ActiveInputReadV1 (TS2322 fix)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧭️navigator-camera/🟦️.tsx`: Full ActiveInputReadV1 reads and ResizeObserver stub
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🧰️window-actions-and-commands/🦀️.rs`: resolve_tool_shortcut_id_v1 returns the first declared matching tool
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs`: Tool shortcut routed in the idle keyboard gate before app keybindings
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📄️shell-docs/🧪️tests/🦀️.rs`: Fixture and independent reference matcher tests for tool shortcuts

## Build and warden policy

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json`: Carving entry semio_hub_stdio_semio measured 4851 MB, budget 5336 MB
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧢️unit-ceiling/🔣️.json`: Corpus rows for the semio aggregate, two fixtures moved to semio_hub_cad_component
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧢️unit-ceiling/🟦️.ts`: Test title states the measured 4851 MB

## Hub

- `🌎️hub/🧩️compositions/🗄️stdio/🧪️tests/✏️editor-catalog/🦀️.rs`: Asserts every editor declares the Source window kind with its body key
- `🌎️hub/🧩️compositions/🗄️stdio/🧪️tests/🧫️fixtures/✏️editor-catalog/🔣️.json`: Fixture key sourceWindow
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/📦️packages/🦀️rust/Cargo.toml`: Dev-dependencies for the generated descriptor_is_fresh test
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️component/🔣️.json`: Regenerated descriptor (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️component/🛂️.descriptor.semio`: Regenerated descriptor pair (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️component/🔣️.json`: Regenerated descriptor (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️component/🛂️.descriptor.semio`: Regenerated descriptor pair (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🔣️.json`: Regenerated descriptor (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🛂️.descriptor.semio`: Regenerated descriptor pair (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧩️component/🔣️.json`: Regenerated descriptor (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧩️component/🛂️.descriptor.semio`: Regenerated descriptor pair (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component/🔣️.json`: Regenerated descriptor (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component/🛂️.descriptor.semio`: Regenerated descriptor pair (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔢️binary/🧩️component/🔣️.json`: Regenerated descriptor (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔢️binary/🧩️component/🛂️.descriptor.semio`: Regenerated descriptor pair (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🎵️media/🧩️component/🔣️.json`: Regenerated descriptor (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🎵️media/🧩️component/🛂️.descriptor.semio`: Regenerated descriptor pair (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔺️mesh/🧩️component/🔣️.json`: Regenerated descriptor (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔺️mesh/🧩️component/🛂️.descriptor.semio`: Regenerated descriptor pair (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/🔣️.json`: Regenerated descriptor (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/🛂️.descriptor.semio`: Regenerated descriptor pair (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🖼️image/🧩️component/🔣️.json`: Regenerated descriptor (native emit, was stale)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🖼️image/🧩️component/🛂️.descriptor.semio`: Regenerated descriptor pair (native emit, was stale)

## Removed

No repo file was reported removed. Code symbols removed in place are: `source_row` and the Source section of the details tree, `stable_addressed_table_window_kind`, the `set-cell` window action, the single-line `range formula` fallback in `xlsx_cell_command_from_action`, `clipboard::window_definition` (Strict and Transitional now register the grid as Base does), the builder loop that bound `setActiveTool` to app keybindings, the `newName` argument, `reserve_retained_items` and `release_retained_reserve` (now `reserve_turn_floor` and `release_turn_reserve`), and the `#[ignore]` on `worksheet_lifecycle_commands_from_the_palette_settle_under_the_interactive_grant`.

Ticket files named in the reports and checked with `ls` that are no longer present (reported as removed or deleted): `🗑️generated/ts/tsconfig.scoped.json`, `🗑️generated/cargo`, `🗑️generated/contract-cargo`, `🗑️generated/saved.xlsx`, `🗑️generated/add-sheet-stall`, `🗑️generated/descriptors`. They are not in the lists below.

Excluded on purpose: `collection-arena` (in-flight framework arena change by another agent), `🪟️main/🧪️tests/🔬️unit/🦀️.rs` (another agent's test that still calls the 4-argument `render_navigator`), `collection-and-table-laws` and `🔬️unit/🦀️.rs` under the details contract (not claimed as changed), and the `.claude/launch.json` and `xlsx-pane-boot` launch entry (the report says not made).

## Ticket files

### Scripts and reports to keep (`*.sh`, `*.ts`, `*.py`, `*.md`, plus `🎫️ticket.json`)

- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/add-sheet-console.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/add-sheet-stall.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/builder-cargo.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/cell-commands-and-tools.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/changed-files.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/command-ingress-livelock.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/compact-tree-controls-live.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/compact-tree-controls.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/contract-cargo.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/details-source-split.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/framework-cargo.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/framework-scope-api.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/grant-run.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/hub-cargo.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/hub-descriptors-and-catalog.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/hub-descriptors.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/integration.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/intent-route-latency.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/job-context-close-denials.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/measure-semio.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/mounted-owner-authority.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/navigator-worksheet-lifecycle.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/note-shell-command-completion.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/openpyxl-compare.py`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/peak.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/pinned-grid-edit.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/receiving-admission-exit.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/receiving-gate-mystery.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/resource-guard.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/root-cargo.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/run-semio-descriptor.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/semio-descriptor-bound.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/shell-cargo.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/tool-shortcuts-native.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/tool-shortcuts.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/transitional-media-in.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/ts-typecheck.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/turn-starvation-fix.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/worker-admission-starvation.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-cargo.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-pane-boot.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-pane-boot.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-philosophy-audit.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-ui-inventory.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-window-model-harness.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-window-model-journey.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-window-model-journey.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-window-model-oracle.py`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🎫️ticket.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/📌️important/📝️.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/📐️design.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/📓️progress.md`

### Generated output to delete (`🗑️generated/`)

- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/changed-files/build.sh`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/changed-files/entries.tsv`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/changed-files/write.py`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/add-sheet-console-button.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/console-de.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/console-en.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/01-boot.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/02-array-created.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/03-select-again.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/04-two-grids.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/05-FAIL-4-window-option-grid-2-pins-another-worksheet-grid-1-follows-the-navigator.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/05-pinned.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/06-navigator-ordered.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/07-navigator-last.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/08-source-dirty.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/09-details-again.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/10-FAIL-6-source-window-text-present-Discard-restores-Details-has-no-Apply-or-Discard.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/10-FAIL-7-save-openpyxl-reads-sheet-order-values-and-the-array-formula.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/checkpoint.xlsx`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/checkpoint.xlsx.expect.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/checkpoint.xlsx.oracle.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/final.xlsx`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/final.xlsx.expect.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/final.xlsx.oracle.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/01-boot.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/02-FAIL-2-tools-Select-and-Array-formula-the-array-line-follows-the-tool.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/02-array-created.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/03-FAIL-2-tools-Select-and-Array-formula-the-array-line-follows-the-tool.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/03-select-again.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/04-FAIL-2-tools-Select-and-Array-formula-the-array-line-follows-the-tool.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/04-FAIL-3-cell-edit-the-edit-shows-in-two-grids.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/04-two-grids.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/05-FAIL-4-window-option-grid-2-pins-another-worksheet-grid-1-follows-the-navigator.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/05-pinned.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/06-FAIL-5-navigator-rename-add-move-up-and-down-remove-last-sheet-stays.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/06-navigator-ordered.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/07-navigator-last.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/08-FAIL-6-source-window-text-present-Discard-restores-Details-has-no-Apply-or-Discard.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/08-source-dirty.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/09-FAIL-6-source-window-text-present-Discard-restores-Details-has-no-Apply-or-Discard.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/09-details-again.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/10-FAIL-6-source-window-text-present-Discard-restores-Details-has-no-Apply-or-Discard.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/10-FAIL-7-save-openpyxl-reads-sheet-order-values-and-the-array-formula.png`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/checkpoint.xlsx`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/checkpoint.xlsx.expect.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/checkpoint.xlsx.oracle.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/final.xlsx`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/final.xlsx.expect.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/final.xlsx.oracle.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/journey.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/mem.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey2/c1.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey2/r1.out`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/measure.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/note/job-test.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/note/native.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/activate.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot.status`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot2.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot3.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot4.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot5.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot6.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot7.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot8.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/build4.start`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/build6.start`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/cargo-semio-hub-stdio-component-1.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/cargo-semio-hub-stdio-component-2.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/cargo-semio-hub-stdio-component-3.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/cargo-semio-hub-stdio-office-component-1.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/cargo-semio-hub-stdio-office-component-2.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/publish.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/support.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/vite-6272.log`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/vite.pid`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/body-classified.out`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/classify.py`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/depth.out`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/depth.py`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/ext-runtime.out`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/files.txt`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/i18n-scan.out`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/recent-all.txt`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/rs-strings.out`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/scan.out`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/scan.py`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/ui-candidates.txt`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/ts/tsconfig.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/ts/vitest.nav.config.mjs`

`🗑️generated/rules-audit/` is not named in any report. It was written after the last progress entry, so confirm its owner before deleting it.

## Close list

✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🧫️fixtures/🧮️array-selection/🔣️.json
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🧫️fixtures/🧮️array-selection/🐍️.py
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🔬️unit/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/worksheet-selection.json
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎮️commands/workbook.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🧫️fixtures/workbook-commands.json
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️shell-commands/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🧪️tests/🔬️edit-rules-laws/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🧪️tests/🔬️clipboard-laws/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust/Cargo.toml
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🔁️lifecycle.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🪟️windows.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🎛️control.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/📦️packages/🦀️rust/Cargo.toml
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/✏️editor/🎭️modes/✏️edit/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/👁️viewer/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/👁️viewer/🎭️modes/👁️view/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/✏️editor/🎭️modes/✏️edit/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/✏️editor/🧪️tests/🔬️media-in/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/👁️viewer/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/👁️viewer/🎭️modes/👁️view/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🪟️window-kit/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🌲️detail-tree-and-window/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🧪️tests/🔬️unit/🪟️window-kind-laws/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🧪️tests/🧫️fixtures/🪟️window-kinds/🔣️.json
✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/🧪️tests/🧫️fixtures/🪟️window-kinds/🐍️independent-check.py
✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧪️tests/🎟️details-arena-headroom/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧪️tests/📊️table-arena-headroom/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/tests.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf14/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf17/🦀️.rs
🌎️hub/🧩️compositions/🗄️stdio/🧪️tests/✏️editor-catalog/🦀️.rs
🌎️hub/🧩️compositions/🗄️stdio/🧪️tests/🧫️fixtures/✏️editor-catalog/🔣️.json
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/📦️packages/🦀️rust/Cargo.toml
🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs
🧰️framework/🔨️modules/🧵️job/⏱️context/🪟️facade/🦀️.rs
🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs
🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️tests/🛟️turn-reserve/🦀️.rs
🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️tests/🛟️turn-reserve/🔣️.json
🧰️framework/🔨️modules/🧵️job/⏱️context/📦️packages/🦀️rust/Cargo.toml
🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/📦️stock/🎟️scope/🦀️.rs
🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🧪️tests/🎟️scope-quote/🦀️.rs
🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🧪️tests/🎟️scope-quote/🔣️.json
🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🧪️tests/🎟️scope-quote/🐍️.py
🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🦀️.rs
🧰️framework/🔨️modules/🧵️job/♻️retirement/🎟️context/🧪️tests/🎟️work/🦀️.rs
🧰️framework/🔨️modules/🧵️job/♻️retirement/🎟️context/🧪️tests/🎟️work/🔣️.json
🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🧭️value-cursor/🦀️.rs
🧰️framework/🔨️modules/🎒️pack/🌱️intrinsic/🎮️retained/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/📥️receiving/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🔣️.json
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🧪️tests/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏇️mounted-owner/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏇️mounted-owner/🧪️tests/🔬️rust-package-commands/🟦️.ts
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🔣️.json
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🧩️app/🏗️try-build-definition/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-app-builder/📋️clipboard-history-panel-actions-and-tools/🦀️.rs
🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🗜️value-controls/🟦️.ts
🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🗜️value-controls/🪝️fit/🟦️.ts
🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🍃️item/🟦️.tsx
🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🎨️chrome/🟦️.tsx
🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔳️ButtonGroup/🟦️.tsx
🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🗜️tree-value-controls/🦀️.rs
🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📐️flex/🧮️flex-tree/🦀️.rs
🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📌️mounted_layout/📐️text-admission-and-measure-steps/🦀️.rs
🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/🎨️node-painting-with-driver/🎛️control-nodes/🦀️.rs
🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🦀️.rs
🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🧱️layout-stack/🧪️tests/🥣️companion/🦀️.rs
🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🖌️render/🟦️.ts
🧰️framework/🔨️modules/🖱️ui/🧪️tests/🗜️tree-value-controls/🟦️.ts
🧰️framework/🔨️modules/🖱️ui/🧪️tests/🗜️tree-value-controls/🦀️.rs
🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🗜️tree-value-controls/🔣️.json
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🛠️tool-shortcuts/🔣️.json
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🛠️tool-shortcuts/🟦️.ts
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/📜️script.ts
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧭️navigator-camera/🟦️.tsx
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🧰️window-actions-and-commands/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📄️shell-docs/🧪️tests/🦀️.rs
🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json
🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧢️unit-ceiling/🔣️.json
🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧢️unit-ceiling/🟦️.ts
🌎️hub/🧩️compositions/🗄️stdio/🧩️component/🔣️.json
🌎️hub/🧩️compositions/🗄️stdio/🧩️component/🛂️.descriptor.semio
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️component/🔣️.json
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️component/🛂️.descriptor.semio
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🔣️.json
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🛂️.descriptor.semio
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧩️component/🔣️.json
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧩️component/🛂️.descriptor.semio
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component/🔣️.json
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component/🛂️.descriptor.semio
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔢️binary/🧩️component/🔣️.json
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔢️binary/🧩️component/🛂️.descriptor.semio
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🎵️media/🧩️component/🔣️.json
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🎵️media/🧩️component/🛂️.descriptor.semio
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔺️mesh/🧩️component/🔣️.json
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔺️mesh/🧩️component/🛂️.descriptor.semio
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/🔣️.json
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/🛂️.descriptor.semio
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🖼️image/🧩️component/🔣️.json
🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🖼️image/🧩️component/🛂️.descriptor.semio
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/🏅️standards/🔖️1.0/🪆️subsets/🎩️header/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/🏅️standards/🔖️5/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/🏅️standards/🔖️energyplus/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🌐️iso21320/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/9️⃣89a/🪆️subsets/🧱️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🔬️tiny/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🔰️basic/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🏢️cobie/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🤝️cv20/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧮️sav/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/1️⃣cc1/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/2️⃣cc2/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/3️⃣cc3/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/4️⃣cc4/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/5️⃣cc5/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/6️⃣cc6/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🏅️standards/🔖️8.0/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🏅️standards/🔖️ecma-376/🪆️subsets/📏️strict/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🏅️standards/🔖️ecma-376/🪆️subsets/🔄️transitional/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/✅️valid/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/🏅️standards/🔖️ascii/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/4️⃣ac1018/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/🏅️standards/🔖️r12/🪆️subsets/📰️header/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧾️document/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/🏅️standards/🔖️1.0/🪆️subsets/✳️any/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🏅️standards/🔖️rfc8259/🪆️subsets/🛜️i-json/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🏅️standards/🔖️rfc8259/🪆️subsets/🧱️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🌊️flow/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎞️animation/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎬️video/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🏛️model/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📊️table/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📐️cad/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📑️document/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📦️object/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔊️audio/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔤️text/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧰️kit/✏️editor/🦀️.rs
✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🦀️.rs
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/add-sheet-console.ts
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/add-sheet-stall.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/builder-cargo.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/cell-commands-and-tools.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/changed-files.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/command-ingress-livelock.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/compact-tree-controls-live.ts
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/compact-tree-controls.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/contract-cargo.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/details-source-split.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/framework-cargo.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/framework-scope-api.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/grant-run.ts
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/hub-cargo.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/hub-descriptors-and-catalog.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/hub-descriptors.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/integration.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/intent-route-latency.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/job-context-close-denials.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/measure-semio.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/mounted-owner-authority.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/navigator-worksheet-lifecycle.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/note-shell-command-completion.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/openpyxl-compare.py
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/peak.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/pinned-grid-edit.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/receiving-admission-exit.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/receiving-gate-mystery.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/resource-guard.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/root-cargo.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/run-semio-descriptor.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/semio-descriptor-bound.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/shell-cargo.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/tool-shortcuts-native.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/tool-shortcuts.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/transitional-media-in.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/ts-typecheck.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/turn-starvation-fix.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/worker-admission-starvation.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-cargo.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-pane-boot.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-pane-boot.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-philosophy-audit.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-ui-inventory.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-window-model-harness.ts
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-window-model-journey.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-window-model-journey.ts
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-window-model-oracle.py
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🎫️ticket.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/📌️important/📝️.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/📐️design.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/📓️progress.md
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/changed-files/build.sh
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/changed-files/entries.tsv
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/changed-files/write.py
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/add-sheet-console-button.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/console-de.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/console-en.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/01-boot.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/02-array-created.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/03-select-again.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/04-two-grids.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/05-FAIL-4-window-option-grid-2-pins-another-worksheet-grid-1-follows-the-navigator.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/05-pinned.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/06-navigator-ordered.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/07-navigator-last.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/08-source-dirty.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/09-details-again.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/10-FAIL-6-source-window-text-present-Discard-restores-Details-has-no-Apply-or-Discard.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/10-FAIL-7-save-openpyxl-reads-sheet-order-values-and-the-array-formula.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/checkpoint.xlsx
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/checkpoint.xlsx.expect.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/checkpoint.xlsx.oracle.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/final.xlsx
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/final.xlsx.expect.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/de/final.xlsx.oracle.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/01-boot.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/02-FAIL-2-tools-Select-and-Array-formula-the-array-line-follows-the-tool.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/02-array-created.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/03-FAIL-2-tools-Select-and-Array-formula-the-array-line-follows-the-tool.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/03-select-again.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/04-FAIL-2-tools-Select-and-Array-formula-the-array-line-follows-the-tool.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/04-FAIL-3-cell-edit-the-edit-shows-in-two-grids.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/04-two-grids.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/05-FAIL-4-window-option-grid-2-pins-another-worksheet-grid-1-follows-the-navigator.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/05-pinned.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/06-FAIL-5-navigator-rename-add-move-up-and-down-remove-last-sheet-stays.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/06-navigator-ordered.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/07-navigator-last.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/08-FAIL-6-source-window-text-present-Discard-restores-Details-has-no-Apply-or-Discard.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/08-source-dirty.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/09-FAIL-6-source-window-text-present-Discard-restores-Details-has-no-Apply-or-Discard.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/09-details-again.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/10-FAIL-6-source-window-text-present-Discard-restores-Details-has-no-Apply-or-Discard.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/10-FAIL-7-save-openpyxl-reads-sheet-order-values-and-the-array-formula.png
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/checkpoint.xlsx
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/checkpoint.xlsx.expect.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/checkpoint.xlsx.oracle.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/final.xlsx
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/final.xlsx.expect.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/en/final.xlsx.oracle.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/journey.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey/mem.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey2/c1.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/journey2/r1.out
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/measure.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/note/job-test.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/note/native.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/activate.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot.status
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot2.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot3.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot4.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot5.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot6.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot7.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/boot8.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/build4.start
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/build6.start
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/cargo-semio-hub-stdio-component-1.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/cargo-semio-hub-stdio-component-2.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/cargo-semio-hub-stdio-component-3.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/cargo-semio-hub-stdio-office-component-1.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/cargo-semio-hub-stdio-office-component-2.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/publish.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/support.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/vite-6272.log
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/pane/vite.pid
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/body-classified.out
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/classify.py
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/depth.out
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/depth.py
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/ext-runtime.out
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/files.txt
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/i18n-scan.out
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/recent-all.txt
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/rs-strings.out
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/scan.out
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/scan.py
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/rules-audit/ui-candidates.txt
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/ts/tsconfig.json
.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/🗑️generated/ts/vitest.nav.config.mjs
