from pathlib import Path
root=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📤️export/🦀️.rs")
s=p.read_text()
old="fn svg_layer(layer: &Value, definitions: &mut String, next: &mut usize, maximum: usize) -> Result<String, Fault> {\n    use std::fmt::Write;"
assert s.count(old)==1
s=s.replace(old,old+"\n\n    let definitions_start = definitions.len();")
start=s.index('    let mut clips = Vec::new();',s.index('fn svg_layer('));end=s.index('\n}\n\n/// 🖼️ `pages`',start)
s=s[:start]+'    svg_clips(layer, drawn, definitions, definitions_start, next, maximum)'+s[end:]
anchor='/// 🖌️ One canvas layer as SVG, its gradient and clips declared in `definitions`.'
assert s.count(anchor)==1
s=s.replace(anchor,(root/'svg-clip-budget-candidate.rs').read_text()+'\n'+anchor)
out=root/'🗑️generated'/'svg-clip-budget.rs';out.parent.mkdir(exist_ok=True);out.write_text(s);print(out)
