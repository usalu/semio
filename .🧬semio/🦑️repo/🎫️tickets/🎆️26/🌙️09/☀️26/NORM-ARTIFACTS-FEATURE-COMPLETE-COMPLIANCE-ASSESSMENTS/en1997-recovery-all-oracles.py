from pathlib import Path
import importlib.util,runpy,sys
w=runpy.run_path(str(Path(__file__).with_name("en1997-interface-recovery-oracle.py")));engine=w["engine"];sys.modules["🐍️"]=engine
class Captured:
 def __init__(self,_):self.handlers={}
 def oracle(self,name,handler):self.handlers[name]=handler;return self
engine.Adapter=Captured
class Context:
 def __init__(self,base):self.base=base
 def input_bytes(self,uri):return (self.base/"🧪️tests/🧫️fixtures/🧬️mutations"/uri.removeprefix("shared://🧬️mutations/")).read_bytes()
paths=sorted(Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts").glob("*/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/*mutate*/🐍️.py"));errors=[];count=0
for n,path in enumerate(paths):
 try:
  spec=importlib.util.spec_from_file_location("recovery_family_"+str(n),path);family=importlib.util.module_from_spec(spec);spec.loader.exec_module(family);built=family.adapter();ctx=Context(path.parents[2]);fail=0
  for name,handler in built.handlers.items():
   if name=="identity-round-trip":continue
   count+=1
   try:handler(ctx)
   except Exception as e:fail+=1;errors.append((str(path),name,str(e).splitlines()[0] if str(e) else type(e).__name__))
  print(path.parents[6].name,len(built.handlers)-1,fail,flush=True)
 except Exception as e:errors.append((str(path),"registration",str(e)));print(path,"registration failed",e,flush=True)
report=Path(__file__).with_name("en1997-recovery-oracle-failures-2026-12-11.md");report.write_text("# Independent mutation recovery audit\n\nCurrent unmodified adapter execution after companion fix; ticket-local interface set/inverse uses the schema-default projection separately. Identity/carrier tests excluded. No errors suppressed.\n\n"+"Families: %d; handlers: %d; failures: %d.\n\n"%(len(paths),count,len(errors))+"\n".join("- `%s` `%s`: %s"%e for e in errors)+"\n");print("total",count,"failed",len(errors),"report",report)
raise SystemExit(bool(errors))
