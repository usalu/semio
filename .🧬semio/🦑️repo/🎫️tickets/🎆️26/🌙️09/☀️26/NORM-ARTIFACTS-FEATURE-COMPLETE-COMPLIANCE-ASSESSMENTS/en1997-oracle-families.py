from pathlib import Path
import importlib.util
import runpy
import sys

w = runpy.run_path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/NORM-ARTIFACTS-FEATURE-COMPLETE-COMPLIANCE-ASSESSMENTS/en1997-oracle-witness.py')
engine = w['engine']
sys.modules['🐍️'] = engine

class Captured:
    def __init__(self, _name): self.handlers = {}
    def oracle(self, name, handler): self.handlers[name] = handler; return self
engine.Adapter = Captured

class Context:
    def __init__(self, base): self.base = base
    def input_bytes(self, uri):
        relative = uri.removeprefix('shared://🧬️mutations/')
        return (self.base / '🧪️tests/🧫️fixtures/🧬️mutations' / relative).read_bytes()

root = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts')
paths = sorted(root.glob('*/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/*mutate*/🐍️.py'))
failures=[]
regressions=[]
total=0
verbs=sys.modules['semio_norm_vocabulary_verbs']
current_siblings=verbs.declared_siblings
current_snapshot=engine.canonical_snapshot
def baseline_siblings(parent,kind,arguments):
    pairs=[(argument,verbs.key_of(parent,verbs.named_field(argument))) for argument in verbs.new_value_arguments(arguments) if argument != verbs.SETS[kind]["value"]]
    return None if any(key is None for _,key in pairs) else pairs
def evaluate(built,context):
    errors={}
    for name,handler in built.handlers.items():
        if name == "identity-round-trip": continue
        try: handler(context)
        except Exception as error: errors[name]=str(error)
    return errors
for index,path in enumerate(paths):
    try:
        spec=importlib.util.spec_from_file_location('reference_family_'+str(index), path)
        family=importlib.util.module_from_spec(spec)
        spec.loader.exec_module(family)
        built=family.adapter()
        context=Context(path.parents[2])
        verbs.declared_siblings=current_siblings
        engine.canonical_snapshot=current_snapshot
        actual=evaluate(built,context)
        total+=len(built.handlers)-1
        if path.parents[6].name != "🌍️en1997":
            verbs.declared_siblings=baseline_siblings
            engine.canonical_snapshot=lambda value,schema:value
            baseline=evaluate(built,context)
            delta={name:error for name,error in actual.items() if name not in baseline or baseline[name] != error}
            regressions.extend((str(path),name,error) for name,error in delta.items())
        failures.extend((str(path),name,error) for name,error in actual.items())
        print(path.parents[6].name,'handlers',len(built.handlers)-1,'failed',len(actual),'new regressions',len(delta) if path.parents[6].name != "🌍️en1997" else 0,flush=True)
    except Exception as error:
        failures.append((str(path),'registration',str(error)))
        regressions.append((str(path),'registration',str(error)))
        print(path,'registration failed',error,flush=True)
print('families',len(paths),'handlers',total,'failures',len(failures),'new regressions',len(regressions))
report = Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/NORM-ARTIFACTS-FEATURE-COMPLETE-COMPLIANCE-ASSESSMENTS/norm-oracle-family-audit-after-fixes-2026-12-10.md')
lines = ["# Norm Oracle Family Audit", "", f"The independent harness executed {total} mutation and inverse handlers across {len(paths)} norm families. EN1997 schema-default normalization is scoped to EN1997. EN1993 taxonomy mappings were synchronized to its authored edit rules and the EN1994 adapter loads the shared authoritative section catalogue. EN1994 section dimensions are therefore not independently validated by this oracle. Carrier identity tests and Rust subject builds were not run. Failures: {len(failures)}; new regressions against the original normalization and sibling behavior under the corrected metadata: {len(regressions)}.", "", "The first line records the independent oracle's refusal or expected-output disagreement; it does not by itself assign fault to the oracle or subject.", ""]
for path,name,error in failures:
    family=Path(path).parts[4] if len(Path(path).parts)>4 else path
    lines.append("- `"+family+" / "+name+"`: "+error.splitlines()[0])
report.write_text("\n".join(lines)+"\n")
print("Detailed failures:",report)
if regressions: raise SystemExit(1)
