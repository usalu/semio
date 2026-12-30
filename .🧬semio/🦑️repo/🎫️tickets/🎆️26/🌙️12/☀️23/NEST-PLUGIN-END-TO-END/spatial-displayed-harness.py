import json, pathlib, subprocess, sys
root = pathlib.Path.cwd()
base = root / "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪺️nest"
source = (base / "👁️view/🦀️.rs").read_text()
start = source.index("impl Nest3dRunView {")
end = source.index("\n}\n", start) + 2
fixture = json.loads((base / "🧪️tests/🧫️fixtures/🔣️displayed.json").read_text())
generated = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END/🗑️generated"
generated.mkdir(exist_ok=True)
code = "type Placement3d = u32;\nstruct Nest3dRunView { live: Vec<u32>, best: Vec<u32> }\n" + source[start:end] + "\nfn main() {\n"
for case in fixture["cases"]:
    code += f"let view = Nest3dRunView {{ live: vec!{case[chr(108)+chr(105)+chr(118)+chr(101)]}, best: vec!{case[chr(98)+chr(101)+chr(115)+chr(116)]} }}; assert_eq!(view.displayed_rows(), &{case[chr(101)+chr(120)+chr(112)+chr(101)+chr(99)+chr(116)+chr(101)+chr(100)]});\n"
code += "}\n"
rs, binary = generated / "spatial-displayed.rs", generated / "spatial-displayed"
rs.write_text(code)
subprocess.run(["rustc", "--edition=2021", str(rs), "-o", str(binary)], check=True)
result = subprocess.run([str(binary)])
rs.unlink(); binary.unlink()
sys.exit(result.returncode)
