"""🔎 Check detached density patch anchors without writing product files."""
from pathlib import Path
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[6]
patch=(HERE/'central-air-density-precompute.patch').read_text().splitlines()
files={}; current=None; chunk=[]; added=None
def apply():
    if not chunk: return
    before='\n'.join(line[1:] for line in chunk if line[:1] in (' ','-'))+'\n'
    after='\n'.join(line[1:] for line in chunk if line[:1] in (' ','+'))+'\n'
    text=files[current]; assert text.count(before)==1,(current,before[:150],text.count(before))
    files[current]=text.replace(before,after,1);chunk.clear()
for line in patch:
    if line.startswith('*** Update File: '):
        apply();current=line[len('*** Update File: '):];files[current]=(ROOT/current).read_text()
    elif line.startswith('*** Add File: '):
        apply();added=line[len('*** Add File: '):];current=None
    elif added is not None and line.startswith('+'):
        continue
    elif line=='@@': apply()
    elif line=='*** End Patch': apply()
    elif line.startswith((' ','+','-')) and not line.startswith('***'): chunk.append(line)
assert len(files)==7 and added and not (ROOT/added).exists()
builder=next(value for key,value in files.items() if 'precompute-builder' in key)
air=next(value for key,value in files.items() if 'air-timestep' in key)
assert builder.count('props::standard_air_density_at_elevation(')==1
assert 'standard_air_density_at_elevation(' not in air
assert 'pre.standard_air_density_kg_m3.ok_or(())?' in air
assert 'model.air_system_designs.is_empty() { PrecomputeStage::Complete }' in builder
print('PASS: seven source files, exact unique patch anchors, one staged call, deferred invalid-density refusal')
