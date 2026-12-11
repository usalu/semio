from pathlib import Path
import importlib.util
import runpy
import sys

bootstrap=runpy.run_path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/NORM-ARTIFACTS-FEATURE-COMPLETE-COMPLIANCE-ASSESSMENTS/en1997-oracle-witness.py')
engine=bootstrap['engine']
sys.modules['🐍️']=engine
class Captured:
    def __init__(self,_name): self.handlers={}
    def oracle(self,name,handler): self.handlers[name]=handler;return self
engine.Adapter=Captured
path=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🌬️mutate-din16798-1/🐍️.py')
spec=importlib.util.spec_from_file_location('din16798_reference',path);module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
class Context:
    def input_bytes(self,uri):
        relative=uri.removeprefix('shared://🧬️mutations/')
        return (path.parents[2]/'🧪️tests/🧫️fixtures/🧬️mutations'/relative).read_bytes()
context=Context();adapter=module.adapter();failures=[]
for name,handler in adapter.handlers.items():
    if name=='identity-round-trip':continue
    try:handler(context)
    except Exception as error:failures.append((name,str(error)))
for name,error in failures:print(name,error)
assert not failures, '%d of %d oracle handlers failed'%(len(failures),len(adapter.handlers)-1)
print('DIN16798 generic oracle:',len(adapter.handlers)-1,'mutation and inverse handlers passed.')
import json
from copy import deepcopy
base=path.parents[2]
schema=json.loads((base/'🧬️schema/📸️snapshot/🔣️.json').read_text())
for kind in ['change-vent-inspection-evidence','clear-vent-inspection-evidence','change-vent-monthly-fan-evidence','clear-vent-monthly-fan-evidence']:
    variant=module.VECTORS[kind+'-replace'] if kind.startswith('change-') else module.VECTORS[kind+'-absent']
    leaf=base/'🧪️tests/🧫️fixtures/🧬️mutations'/variant[1]/variant[2]
    read=lambda name:json.loads((leaf/('🔣️.'+name+'.json')).read_text())
    before=engine.canonical_snapshot(read('before'),schema);wire=read('mutation');payload=next(iter(wire.values()))
    after=engine.canonical_snapshot(engine.apply_mutation(deepcopy(before),kind,payload),schema)
    assert after==engine.canonical_snapshot(read('after'),schema),kind
    steps=engine.inverse_mutation(module.KINDS,before,kind,payload)
    assert len(steps)==(1 if kind.startswith('change-') else 0),kind
    for inverse,args in steps:after=engine.canonical_snapshot(engine.apply_mutation(after,inverse,args),schema)
    assert after==before,kind
print('Four additional replace/absent cases preserve native inverse wire shapes.')
