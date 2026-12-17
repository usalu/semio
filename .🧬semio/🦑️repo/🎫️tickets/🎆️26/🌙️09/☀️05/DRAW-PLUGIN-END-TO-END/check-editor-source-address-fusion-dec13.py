"""🧪 Extract the candidate address operation and guard its position for the Rust witness."""
from pathlib import Path
from zipfile import ZipFile
root = Path(__file__).parent / "🗑️generated"
with ZipFile(root / "draw-editor-source-address-fusion-dec13.zip") as archive:
    path, = (name for name in archive.namelist() if "✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs" in name)
    body = archive.read(path).decode()
start = body.index("        for source in &plan.nodes {")
end = body.index("            let Some(mut node) = scene_view::view(plan, source)", start)
section = body[start:end]
assert section.count("for source in &plan.nodes") == 1
operation, = (line.strip() for line in section.splitlines() if "source_addresses.insert" in line)
assert operation == "if edit_ids.contains(id) { source_addresses.insert(id, source.source_path.as_slice()); }"
assert section.index(operation) < section.index("if !all_nodes && matrix.is_none()")
assert "let source_addresses = plan.nodes.iter()" not in body
rust = r'''use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone)]
struct Node { id: String, source_path: Vec<u16>, group: bool }
fn main() {
 let nodes = vec![Node{id:"dup".into(),source_path:vec![0],group:false}, Node{id:"other".into(),source_path:vec![1],group:false}, Node{id:"dup".into(),source_path:vec![2],group:true}, Node{id:"selected".into(),source_path:vec![3],group:false}];
 let edit_ids: BTreeSet<&str> = ["dup", "selected", "missing"].into_iter().collect();
 let mut old_visits = 0;
 let mut old_views = Vec::new();
 for source in &nodes { old_visits += 1; if edit_ids.contains(source.id.as_str()) && !source.group { old_views.push(source.id.as_str()); } }
 let selected_ids = &edit_ids;
 let source_addresses = nodes.iter().inspect(|_| old_visits += 1)
     .filter(|node| selected_ids.contains(node.id.as_str()))
     .map(|node| (node.id.as_str(), node.source_path.as_slice()))
     .collect::<BTreeMap<_, _>>();
 let mut visits = 0;
 let mut views = Vec::new();
 let mut fused = BTreeMap::new();
 for source in &nodes {
     visits += 1;
     let id = source.id.as_str();
     { let source_addresses = &mut fused; OPERATION }
     if !edit_ids.contains(id) { continue; }
     if source.group { continue; }
     views.push(id);
 }
 assert_eq!(source_addresses, fused);
 assert_eq!(fused.get("dup"), Some(&[2_u16].as_slice()));
 assert!(!fused.contains_key("missing"));
 assert_eq!(views, old_views);
 assert_eq!(old_visits, 2 * nodes.len());
 assert_eq!(visits, nodes.len());
 println!("address equality, missing ID, last duplicate unrendered group, order, and visits: {old_visits} -> {visits}");
}
'''
(root / "editor-source-address-fusion-witness.rs").write_text(rust.replace("OPERATION", operation))
print("source guards passed; extracted Rust witness generated")
