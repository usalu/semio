from pathlib import Path
root=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📤️export/🦀️.rs")
s=p.read_text()
old_rgb=(root/'svg-rgb-prebound.rs').read_text();assert s.count(old_rgb)==1
s=s.replace(old_rgb,(root/'svg-shared-color-candidate.rs').read_text())
start=s.index('        *next += 1;',s.index('fn svg_layer('));end=s.index('        paint.push_str(',start)
old=s[start:end];assert old.count('definitions.push_str')==1
s=s[:start]+"""        let id = next.checked_add(1).ok_or_else(|| fault("the SVG gradient ID is too large"))?;
        let gradient = svg_gradient(fill, stops, id, maximum)?;
        definitions.try_reserve(gradient.len()).map_err(|_| fault("there is not enough memory to collect the SVG output"))?;
        definitions.push_str(&gradient);
        *next = id;
"""+s[end:]
anchor='/// 🖌️ One canvas layer as SVG, its gradient and clips declared in `definitions`.'
assert s.count(anchor)==1
s=s.replace(anchor,(root/'svg-gradient-budget-candidate.rs').read_text()+'\n'+anchor)
out=root/'🗑️generated'/'svg-gradient-budget.rs';out.parent.mkdir(exist_ok=True);out.write_text(s);print(out)
