import importlib.util,sys,pathlib,types
root=pathlib.Path.cwd();host=types.ModuleType('semio_repo_test');host.Adapter=type('Adapter',(),{});host.Outcome=type('Outcome',(),{'__init__':lambda self,projection,raw=None:setattr(self,'projection',projection)});host.digest=lambda x:x;sys.modules['semio_repo_test']=host
path=root/'✏️s/🔌️plugins/📕️norm/🔮️oracles/🏃️execution/🐍️.py';spec=importlib.util.spec_from_file_location('reference',path);engine=importlib.util.module_from_spec(spec);spec.loader.exec_module(engine);sys.modules['🐍️']=engine
class Captured:
 def __init__(self,_):self.handlers={}
 def oracle(self,name,handler):self.handlers[name]=handler;return self
engine.Adapter=Captured
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any';path=base/'🧪️tests/🔩️mutate-en1993-1/🐍️.py';spec=importlib.util.spec_from_file_location('en1993_cases',path);module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module);built=module.adapter()
class Context:
 def input_bytes(self,uri):return (base/'🧪️tests/🧫️fixtures/🧬️mutations'/uri.removeprefix('shared://🧬️mutations/')).read_bytes()
keys=['insert-case','remove-case','change-case-number','change-case-text','change-case-label-en','change-case-label-de','change-case-entry-id'];fail=[]
for key in keys:
 for prefix in ('mutate-','inverse-'):
  name=prefix+key
  try: built.handlers[name](Context());print(name,'passed')
  except Exception as e: print(name,'FAILED',repr(e));fail.append(name)
assert not fail,fail
