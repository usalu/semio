from pathlib import Path
import copy, importlib.util, json, sys, types
root=Path.cwd()
base=root/"✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any"
schema=json.loads((base/"🧬️schema/📸️snapshot/🔣️.json").read_text())
taxonomy=json.loads((root/"✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v1/🔣️.json").read_text())
host=types.ModuleType("semio_repo_test");host.Adapter=type("Adapter",(),{});host.Outcome=type("Outcome",(),{"__init__":lambda self,projection,raw=None:setattr(self,"projection",projection)});host.digest=lambda x:x;sys.modules["semio_repo_test"]=host
path=root/"✏️s/🔌️plugins/📕️norm/🔮️oracles/🏃️execution/🐍️.py"
spec=importlib.util.spec_from_file_location("en1997_recovery_engine",path);engine=importlib.util.module_from_spec(spec);spec.loader.exec_module(engine)
engine.declare_kinds([r for r in taxonomy["rows"] if r.get("artifact")=="🌍️en1997"])
def canonical(value,node=schema):
 if "$ref" in node:
  target=schema
  for part in node["$ref"].removeprefix("#/").split("/"):target=target[part.replace("~1","/").replace("~0","~")]
  node=target
 if isinstance(value,dict):
  value=dict(value)
  for key,child in node.get("properties",{}).items():
   if key not in value and "default" in child:value[key]=copy.deepcopy(child["default"])
   if key in value:value[key]=canonical(value[key],child)
 elif isinstance(value,list):value=[canonical(x,node.get("items",{})) for x in value]
 return value
fixture=base/"🧪️tests/🧫️fixtures/🧬️mutations/🏛️change-footing-interface/✅apply"
def read(n):return json.loads((fixture/("🔣️."+n+".json")).read_text())
before=canonical(read("before"));after=canonical(read("after"));wire=read("mutation");args={k:v for k,v in wire.items() if k!="mutation"};kind="change-footing-interface"
actual=canonical(engine.apply_mutation(before,kind,args));assert actual==after
for inverse,payload in engine.inverse_mutation([kind],before,kind,args):actual=canonical(engine.apply_mutation(actual,inverse,payload))
assert actual==before
print("independent current generic mutation engine: interface set and inverse passed with schema-default projection")
