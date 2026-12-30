import json,subprocess
from pathlib import Path
target=Path(__file__).parent/'🗑️generated/target'
report=(target/'cargo-timings/cargo-timing.html').read_text()
units=json.JSONDecoder().raw_decode(report.split('const UNIT_DATA = ')[1])[0]
data=json.loads(subprocess.check_output([target/'debug/semio','cli','codebase'],timeout=48))
path=data['builds']['criticalPath']
assert path['source']=='cargo-timings'
jobs={row['i']:row for row in units if row['duration']>0}
def longest(i):
 r=jobs[i]
 start=round(r['start']*1000)
 return round(r['duration']*1000)+max([0]+[longest(pred)-max(0,round(p['duration']*1000)+round(p['start']*1000)-start) for pred,p in jobs.items() if p['start']<r['start'] and i in p['unblocked_units']+p['unblocked_rmeta_units']])
assert path['durationMs']==max(map(longest,jobs))
assert sum(t['durationMs'] for t in path['tasks'])==path['durationMs']
assert sum(round(r['duration']*1000) for r in jobs.values())==path['totalUnitMs']
print('CLI verified',len(jobs),'compiler units',len(path['tasks']),'critical units',len(data['builds']['health']),'reported crates')
print('Build coverage',len(data['builds']['workers']),len(data['builds']['runs']),len(data['builds']['timings']),{k:len(v) if type(v)==list else v for k,v in data['work'].items()})
