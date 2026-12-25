import os
W="/Users/ueli/.l/3f08/"
E="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"; I=E+"🗣️Interpreter/"
X="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/"
U="🧰️framework/🔨️modules/🖱️ui/🧱️elements/"
M={I+"🎛️control-port/container.tsx":["CompactPanelContext","COMPACT_PANEL_CLASS"],I+"🧱️node-tree/🟦️.tsx":["PanelField","data-panel-close","  Button,"],
I+"🧮️cell-grid/🖼️view/🟦️.tsx":["isolate flex","shown: packed ? value"],I+"🧮️cell-grid/🖼️figures/🟦️.ts":["selected: typeof"],I+"🧮️cell-grid/🗽️figure-layer/🟦️.tsx":["const held = list.items.find"],I+"🧮️cell-grid/🧷️context/🟦️.ts":["shown?: string"],I+"✍️input-views/🟦️.tsx":["cell?.shown"],
E+"🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx":["actionNeedsAnswer","offeredActionLabel"],E+"🏛️ShellHost/📋️panel-hosting/🔸️search-items/🟦️.tsx":["actionNeedsAnswer(definition)","offeredActionLabel(resolved","commandCategoryLabel(category)"],E+"🛠️ShellHelpers/🎛️command-registry/🟦️.tsx":["offeredActionLabel(entry"],E+"🛠️ShellHelpers/🪟️window-panes/🟦️.tsx":["offeredActionLabel(action","menuCategoryLabel(category)"],E+"🍔️MenuBar/🟦️.tsx":["icon: entry.icon"],
E+"🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx":["engagementSeparatorV1","const toolbar","keybinding-text-interpretation"],U+"🎮️Engagement/🟦️.tsx":["EngagementOptionSeparator key","separator?: boolean"],U+"🪟️Window/🟦️.tsx":["EngagementOptionSeparator key"],
E+"🏛️ShellHost/🗂️local-catalog/📂️files/🟦️.tsx":["declared || localizedLabelTextV1"],E+"🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx":["declaredUntitledNameV1(owner"],E+"🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx":["terminologyBreadcrumbs.untitled"],E+"🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts":["terminologyBreadcrumbs.untitled"],
X+"🦀️.rs":["xlsx_group_commands","compact: bool","menu_laws"],X+"🖼️drawings/view.rs":["fn unasked","xlsx-drawing-hint","Trigger::Abort"],X+"🖼️drawings/object-fields.rs":["Trigger::Abort"],X+"🖼️drawings/🦀️.rs":["chart_corner"],X+"🖼️drawings/figures.rs":["pub fn select"],X+"🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs":["figures::select"],X+"🚦️rules/view.rs":["fn unasked"],X+"🔄️pivot/view.rs":["fn unasked"],X+"🎨️cell-format/🦀️.rs":["separator-{at}"],
"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📊️table/🖼️figures/🦀️.rs":["pub selected: Option<u32>"],"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🧩️app/🏗️try-build-definition/🦀️.rs":['== "untitled"'],"🧰️framework/🔨️modules/🛂️manifest/🍔️menu-bar/🦀️.rs":["; 15]"]}
for rel,marks in M.items():
    for t in ("xlsx-rebased","xlsx-next","xlsx-work/features-large/tree"):
        p=W+t+"/"+rel
        if not os.path.exists(p): continue
        s=open(p).read(); miss=[m for m in marks if m not in s]
        if miss: print(t[:12],rel[-60:],miss)
