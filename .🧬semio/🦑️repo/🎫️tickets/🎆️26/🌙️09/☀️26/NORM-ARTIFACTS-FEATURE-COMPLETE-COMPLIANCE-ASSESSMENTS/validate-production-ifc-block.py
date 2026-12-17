from pathlib import Path
import json, subprocess, tempfile
import ifcopenshell, ifcopenshell.validate

root=Path(__file__).parent
fixture=json.loads((root / "🔣️ifc-block-receipt.json").read_text())
exe=root / "🗑️generated/ifc-box-witness"
def run(dims):
    return subprocess.run(["repo", "capacity", "run", "--memory=256", "--cpu=1", "--", str(exe), *map(str,dims)], capture_output=True, text=True)
for case in fixture["cases"]:
    turn=run(case["dimensions"]); assert turn.returncode==0,(turn.stdout,turn.stderr)
    text=turn.stdout; start=text.index("ISO-10303-21;"); end=text.index("END-ISO-10303-21;",start)+len("END-ISO-10303-21;")
    model=ifcopenshell.file.from_string(text[start:end]); log=ifcopenshell.validate.json_logger();ifcopenshell.validate.validate(model,log,express_rules=True);assert not log.statements,log.statements
    block=model.by_type("IfcCsgSolid")[0].TreeRootExpression;assert [block.XLength,block.YLength,block.ZLength]==case["dimensions"];assert list(block.Position.Location.Coordinates)==[0.,0.,0.];assert model.by_type("IfcSIUnit")[0].Name=="METRE";assert len(model.by_type("IfcRepresentationMap"))==1
    with tempfile.TemporaryDirectory(dir=root / "🗑️generated") as folder:
        path=Path(folder) / "box.ifc";model.write(str(path));assert len(ifcopenshell.open(str(path)).by_type("IfcBlock"))==1
for dims in ([0,1,1],[-1,1,1],["NaN",1,1],["inf",1,1]): assert run(dims).returncode!=0,dims
print(f"IfcOpenShell {ifcopenshell.version} validated and reopened {len(fixture['cases'])} exact-production receipts; invalid numeric values refused")
