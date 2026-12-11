import importlib.util,sys,pathlib,types
root=pathlib.Path.cwd();host=types.ModuleType('semio_repo_test');host.Adapter=type('Adapter',(),{});host.Outcome=type('Outcome',(),{'__init__':lambda self,projection,raw=None:setattr(self,'projection',projection)});host.digest=lambda x:x;sys.modules['semio_repo_test']=host
path=root/'✏️s/🔌️plugins/📕️norm/🔮️oracles/🏃️execution/🐍️.py';spec=importlib.util.spec_from_file_location('reference',path);engine=importlib.util.module_from_spec(spec);spec.loader.exec_module(engine);sys.modules['🐍️']=engine
class Captured:
 def __init__(self,_):self.handlers={}
 def oracle(self,name,handler):self.handlers[name]=handler;return self
engine.Adapter=Captured
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any';path=base/'🧪️tests/⚡️mutate-din18599-1/🐍️.py';spec=importlib.util.spec_from_file_location('din18599_schedule',path);module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module);built=module.adapter()
class Context:
 def input_bytes(self,uri):return (base/'🧪️tests/🧫️fixtures/🧬️mutations'/uri.removeprefix('shared://🧬️mutations/')).read_bytes()
keys=['mutate-change-zone-fan-schedule','inverse-change-zone-fan-schedule','mutate-change-zone-fan-schedule-clear','mutate-change-zone-fan-schedule-noop','mutate-change-zone-fan-schedule-gone'];fail=[]
for name in keys:
 try: built.handlers[name](Context());print(name,'passed')
 except Exception as e: print(name,'FAILED',repr(e));fail.append(name)
assert not fail,fail
import json
for folder in ('✅apply','🧹clear'):
 p=base/'🧪️tests/🧫️fixtures/🧬️mutations/🌀change-zone-fan-schedule'/folder
 read=lambda n:json.loads((p/('🔣️.'+n+'.json')).read_text());before=read('before');wire=read('mutation');args={k:v for k,v in wire.items() if k!='mutation'};kind='change-zone-fan-schedule';mutated=engine.apply_mutation(before,kind,args);assert mutated==read('after');steps=engine.inverse_mutation(module.KINDS,before,kind,args);assert steps
 for inverse_kind,payload in steps:mutated=engine.apply_mutation(mutated,inverse_kind,payload)
 assert mutated==before
print('Set and clear inverses restore their exact starting snapshots.')
