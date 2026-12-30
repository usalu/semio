const fs=require("node:fs"),assert=require("node:assert/strict");
const file="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🖼️thumbnails/🦀️.rs";
let source=fs.readFileSync(file,"utf8");
const changes=[
['    let pages = chosen.iter().map(|page| page_number(*page).to_string()).collect::<Vec<_>>().join(",");\n    let title = format!("{} {pages}", label(locale, "Selected pages", "Ausgewählte Seiten"));',
 '    let pages = "@selected-pages";\n    let title = format!("{} ({})", label(locale, "Selected pages", "Ausgewählte Seiten"), chosen.len());'],
['("extract-pages", vec![("extra", pages.as_str())])','("extract-pages", vec![("extra", pages)])'],
['("edit-pages", vec![("extra", op), ("text", pages.as_str())])','("edit-pages", vec![("extra", op), ("text", pages)])'],
];
for(const [before,after] of changes){assert.equal(source.split(before).length,2,"source drift");source=source.replace(before,after);}
const part=source.slice(source.indexOf("fn selection_actions("),source.indexOf("/// 🫙 The row"));
assert.ok(!part.includes(".join(\",\")"));assert.ok(part.includes('"@selected-pages"'));assert.ok(part.includes("chosen.len()"));
console.log(JSON.stringify({anchors:changes.length,marker:"@selected-pages",applied:false,requires:"typed retained command owner",status:"check-only"}));
