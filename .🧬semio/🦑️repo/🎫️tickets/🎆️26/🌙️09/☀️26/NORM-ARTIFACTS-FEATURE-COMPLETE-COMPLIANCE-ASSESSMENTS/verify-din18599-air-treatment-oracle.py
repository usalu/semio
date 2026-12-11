import importlib.util,sys,types
from pathlib import Path
host=types.ModuleType('semio_repo_test');host.Adapter=type('Adapter',(),{});host.Outcome=type('Outcome',(),{'__init__':lambda self,projection,raw=None:setattr(self,'projection',projection)});host.digest=lambda x:x;sys.modules['semio_repo_test']=host
path=Path('✏️s/🔌️plugins/📕️norm/🔮️oracles/🏃️execution/🐍️.py');spec=importlib.util.spec_from_file_location('reference',path);e=importlib.util.module_from_spec(spec);spec.loader.exec_module(e);sys.modules['🐍️']=e
class Capture:
    def __init__(self,_):self.handlers={}
    def oracle(self,n,h):self.handlers[n]=h;return self
e.Adapter=Capture
p=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/⚡️mutate-din18599-1/🐍️.py');spec=importlib.util.spec_from_file_location('din18599_reference',p);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m);a=m.adapter()
class Context:
    def input_bytes(self,uri):return (p.parents[2]/'🧪️tests/🧫️fixtures/🧬️mutations'/uri.removeprefix('shared://🧬️mutations/')).read_bytes()
for key in ['mutate-change-air-treatment-evidence','inverse-change-air-treatment-evidence']:
    a.handlers[key](Context());print(key,'passed')
