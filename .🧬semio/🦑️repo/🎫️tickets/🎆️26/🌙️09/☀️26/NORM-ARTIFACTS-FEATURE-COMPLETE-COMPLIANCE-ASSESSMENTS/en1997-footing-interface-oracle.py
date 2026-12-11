from pathlib import Path
import json, runpy
w=runpy.run_path(str(Path(__file__).with_name("en1997-oracle-witness.py")))
e=w["engine"];schema=w["schema"];base=w["base"]
fixture=base/"🧪️tests/🧫️fixtures/🧬️mutations/🏛️change-footing-interface/✅apply"
read=lambda name:json.loads((fixture/("🔣️."+name+".json")).read_text())
before=e.canonical_snapshot(read("before"),schema);after=e.canonical_snapshot(read("after"),schema);mutation=read("mutation");args={k:v for k,v in mutation.items() if k!="mutation"};kind="change-footing-interface"
actual=e.canonical_snapshot(e.apply_mutation(before,kind,args),schema);assert actual==after
for inverse_kind,payload in e.inverse_mutation([kind],before,kind,args):actual=e.canonical_snapshot(e.apply_mutation(actual,inverse_kind,payload),schema)
assert actual==before
print("independent mutation oracle: typed footing interface apply and inverse passed")

import importlib.util,sys
sys.modules["🐍️"]=e
class Capture:
 def __init__(self,_):self.handlers={}
 def oracle(self,name,handler):self.handlers[name]=handler;return self
e.Adapter=Capture
spec=importlib.util.spec_from_file_location("en1997_family",base/"🧪️tests/🌍️mutate-en1997-1/🐍️.py")
family=importlib.util.module_from_spec(spec);spec.loader.exec_module(family)
class Context:
 def input_bytes(self,uri):return (base/"🧪️tests/🧫️fixtures/🧬️mutations"/uri.removeprefix("shared://🧬️mutations/")).read_bytes()
handlers=family.adapter().handlers
for name,handler in handlers.items():
 if "change-footing-interface" in name:handler(Context());print("family handler passed:",name)
