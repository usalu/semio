from pathlib import Path
import re
root=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖼️page-picture/🦀️.rs")
s=p.read_text();m=re.search(r'^    fn prepare_layer<S>\([\s\S]+?^    \}',s,re.M);assert m
old=m[0];anchor='''        let faded = |[r, g, b, a]: [f64; 4]| [r, g, b, a * opacity];'''
assert old.count(anchor)==1
candidate=old.replace('fn prepare_layer<S>(', 'fn prepare_layer_fast<S>(',1).replace(anchor,'        if visible[0] >= visible[2] || visible[1] >= visible[3] { return Ok((0, None)); }\n'+anchor)
narrow=old.replace('fn prepare_layer<S>(', 'fn prepare_layer_narrow<S>(',1).replace(anchor,'        if (visible[0] >= visible[2] || visible[1] >= visible[3]) && !layer["segments"].is_array() && !layer["text"].is_object() { return Ok((0, None)); }\n'+anchor)
out=root/'🗑️generated';out.mkdir(exist_ok=True);(out/'raster-empty-clip-old.rs').write_text(old);(out/'raster-empty-clip-fast.rs').write_text(candidate);(out/'raster-empty-clip-narrow.rs').write_text(narrow);print('staged empty bounds experiment')
