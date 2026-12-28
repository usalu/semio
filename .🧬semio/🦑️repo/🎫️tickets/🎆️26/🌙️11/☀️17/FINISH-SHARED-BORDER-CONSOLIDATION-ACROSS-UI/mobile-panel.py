"""📱 Validate the shared mobile tab fixture with SQLite ordering and page partitions."""
import json
import sqlite3
from pathlib import Path

sample = json.loads((Path(__file__).resolve().parents[7] / "🧰️framework/🔨️modules/🖱️ui/🧱️elements/📐️Layout/🧪️tests/🧩️component/mobile-tabs.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as database:
    def leaf(tabs, memory, parent=""):
        if not tabs:
            return []
        query = """
        SELECT value FROM json_each(?)
        ORDER BY (value ->> 'id') IS ? DESC, value ->> 'order', key LIMIT 1
        """
        row = json.loads(database.execute(query, (json.dumps(tabs), memory.get(parent))).fetchone()[0])
        return [row["id"], *leaf(row.get("children"), memory, row["id"])]
    assert leaf(sample["tabs"], {}) == sample["initial"]
    assert leaf(sample["tabs"], sample["memory"]) == sample["remembered"]
    for row in sample["pageFocus"]:
        match = database.execute("SELECT :prior = printf('shell.panel.page.mobile.%d.%d', :depth, :start)", row).fetchone()[0]
        assert ("shell.panel.tab.mobile.transfer" if match else row["prior"]) == row["after"]
    for row in sample["pages"]:
        result = database.execute("""
        WITH RECURSIVE items(i) AS (SELECT 0 UNION ALL SELECT i+1 FROM items WHERE i+1 < :tabs),
        pages AS (SELECT i, i / CASE WHEN :tabs <= max(2, :width / :unit) THEN :tabs ELSE max(1, :width / :unit - 1) END page FROM items)
        SELECT min(i), count(*), CASE WHEN count(*) < :tabs THEN (max(i)+1)%:tabs END
        FROM pages GROUP BY page HAVING :active BETWEEN min(i) AND max(i)
        """, row).fetchone()
        assert result == (row["start"], row["count"], row["next"]), row
print("Verified automatic selection, memory and", len(sample["pages"]), "page partitions")

import sys
if "--native" not in sys.argv:
    sys.exit(0)
import json, os, subprocess, tempfile
from pathlib import Path

here = Path(__file__).parent
generated = here / '🗑️generated'
def definition(src, header):
    start = src.index(header)
    end = src.index('{', start)
    depth = 1
    while depth:
        end += 1
        depth += (src[end] == '{') - (src[end] == '}')
    return src[start:end+1]

def function(src, name):
    return definition(src, 'pub fn ' + name + '(')

node, model, session = [Path(p).read_text(encoding="utf-8") for p in ['🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎛️prefs/⚓️dock-model-and-measures/🦀️.rs', '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⚓️dock-model-and-measures/🦀️.rs', '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⚙️settings-and-dock-persistence/🦀️.rs']]
def tree(item):
    children = ",".join(tree(child) for child in item.get("children", []))
    return 'DockTabNode::branch("{}", "{}", "layers", {}, vec![{}])'.format(item["id"], item["name"], item["order"], children)

source = "#[derive(Clone)]\n" + definition(node, "pub struct DockTabNode") + definition(node, "impl DockTabNode") + function(model, "mobile_panel_reconcile_path") + '''
#[derive(Default)]
struct Dock {
    mobile_panel_path: Vec<String>,
    panel_path_memory: std::collections::HashMap<String,String>,
    mobile_panel_visible: bool,
    mobile_panel_page: Option<(usize,usize)>,
    mobile_panel_folded: Option<String>,
}
struct Sheet { dock:Dock }
impl Sheet {
    fn mobile_panel_tabs(&self) -> Vec<DockTabNode> { vec![''' + ','.join(map(tree,sample['tabs'])) + '''] }
''' + function(session, 'press_mobile_panel_tab') + '''
}
fn main() {
    let mut sheet = Sheet { dock:Dock::default() };
    let tabs = sheet.mobile_panel_tabs();
    sheet.dock.mobile_panel_visible = true;
    sheet.dock.mobile_panel_path = mobile_panel_reconcile_path(&tabs, &[], &sheet.dock.panel_path_memory);
    assert_eq!(sheet.dock.mobile_panel_path, ''' + json.dumps(sample['initial']) + ''');
    for (pressed, expected) in [''' + ','.join('("{}", "{}")'.format(*pair) for pair in sample['steps']) + '''] {
        assert!(sheet.press_mobile_panel_tab(pressed));
        assert_eq!(sheet.dock.mobile_panel_path.last().unwrap(),expected);
    }
    assert_eq!(sheet.dock.mobile_panel_path, ''' + json.dumps(sample['remembered']) + ''');
    assert!(!sheet.press_mobile_panel_tab("view"));
    assert_eq!(sheet.dock.mobile_panel_path, ["command"]);
    assert!(!sheet.press_mobile_panel_tab("command"));
    assert!(!sheet.dock.mobile_panel_visible);
'''
for row in sample["pageFocus"]:
    source += 'let mut focus = Some("{}".to_owned()); DockTabNode::focus_mobile_page(&mut focus, {}, {}, "shell.panel.tab.mobile.transfer"); assert_eq!(focus.as_deref(), Some("{}"));'.format(row["prior"],row["depth"],row["start"],row["after"])
for row in sample["pages"]:
    next_page = "None" if row["next"] is None else "Some({})".format(row["next"])
    source += "assert_eq!(DockTabNode::mobile_page({width}.,{unit}.,{tabs},{active},None),({start},{count},{after}));\n".format(**row,after=next_page)
source += '''for len in 1..=64 {
    for capacity in 1..=16 {
        let mut start = None;
        let mut seen = Vec::new();
        for _ in 0..len {
            let (page, count, next) = DockTabNode::mobile_page(capacity as f32 * 24., 24., len, 0, start);
            seen.extend(page..page+count);
            if next.unwrap_or_default()==0 {break;}
            start=next;
        }
        assert_eq!(seen,(0..len).collect::<Vec<_>>());
    }
}
println!("Passed native navigation and 1024 page cycles");
}
'''
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(dir=generated) as out:
        binary=Path(out)/('mobile.exe' if os.name=='nt' else 'mobile')
        subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-o",str(binary),"-"],input=source.encode(),check=True)
        subprocess.run(["repo","tools","exec","--light","python3","--","-c","import subprocess,sys;subprocess.run([sys.argv[1]],check=True)",str(binary.resolve())],check=True)
finally:
    if not any(generated.iterdir()):
        generated.rmdir()
