from pathlib import Path
import json, sqlite3, subprocess

base=Path.cwd()/"✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any"
fixture=json.loads((base/"🧪️tests/🧫️fixtures/📇️catalogue/sliding-embedded-basis.json").read_text())
doc=json.loads((base/"🧪️tests/🧫️fixtures/🧬️mutations/🏛️change-load-case-precautions/✅apply/🔣️.before.json").read_text())
doc["annex"]="En";doc["designApproach"]="da1Str";doc["layers"]=doc["layers"][:1];layer=doc["layers"][0];layer.update(phiPrimeDeg=30.0,cptQc=0.0,sptN=0.0);doc["footings"]=doc["footings"][:1];foot=doc["footings"][0];foot.update(baseInterfaceFrictionDeg=30.0,baseInterfaceReference="ground report 7");foot["loadCases"]=foot["loadCases"][:1];lc=foot["loadCases"][0];lc.update(verticalPermanent=400000.0,verticalVariable=0.0,horizontalPermanent=0.0,horizontalVariable=200000.0,momentPermanent=0.0,momentVariable=0.0)
for key,value in list(doc.items()):
 if isinstance(value,list) and key not in ("footings","layers"):doc[key]=[]
expected=sqlite3.connect(":memory:").execute("select 300000/(400000/sqrt(3))").fetchone()[0]
for row in fixture["cases"]:
 foot["embedment"]=row["embedmentM"]
 bootstrap = "import runpy,sys,types;sys.modules['numpy']=types.ModuleType('numpy');sys.argv=[sys.argv[1],'--json'];runpy.run_path(sys.argv[0],run_name='__main__')"
 result=subprocess.run(["python3","-c",bootstrap,str(base/"🔮️oracles/⚖️compliance/🐍️.py")],input=json.dumps(doc),text=True,capture_output=True)
 if result.returncode:raise RuntimeError(result.stderr)
 checks=json.loads(result.stdout)["checks"];id=f"en1997.6.5.3.sliding.{foot['id']}.{lc['id']}";value=next(c["utilization"] for c in checks if c["id"]==id)
 assert abs(value-expected)<1e-10,(row,value,expected)
print(f"independent project oracle: all three embedments match SQLite utilization {expected:.9f}")
