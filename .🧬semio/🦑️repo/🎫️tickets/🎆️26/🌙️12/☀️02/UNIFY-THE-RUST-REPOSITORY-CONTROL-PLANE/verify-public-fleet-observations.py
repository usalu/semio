import json
import os
import statistics
import subprocess
import sys
import time
from pathlib import Path

binary = sys.argv[1]
reference = sys.argv[3] if len(sys.argv)>3 else None
environment = {key: value for key, value in os.environ.items() if key not in {'SEMIO_RUN_ID','SEMIO_RUN_DIRECTORY','SEMIO_TICKET_FOLDER','SEMIO_FLEET_SHARE_ATTESTATIONS','SEMIO_FLEET_NATIVE_READER'}}
environment.update(SEMIO_LANGUAGE='en', SEMIO_REPO_PROFILE='json')
forms = ('default','detail')
labels = ('after',) if reference is None else ('before','after')
samples = {(label,mode): [] for label in labels for mode in forms}
witness_root = os.environ.get("SEMIO_FLEET_PROBE_RECEIPTS")

def receipts():
    groups = {name: {} for name in ("lw", "gw")}
    if witness_root is None:
        return groups
    for name in groups:
        for path in (Path(witness_root) / name).glob("*.data"):
            try:
                info = path.lstat()
                groups[name][path.name] = (info.st_ino, info.st_size, info.st_mtime_ns)
            except OSError:
                continue
    return groups

for run in range(int(sys.argv[2])):
    order=labels if run%2==0 else labels[::-1]
    for label,mode in ((label,mode) for mode in forms for label in order):
        runner = reference if label=='before' else binary
        physical_before = receipts()
        start = time.monotonic()
        flags = ['--detail'] if mode == 'detail' else []
        child = subprocess.run([runner, 'fleet','status','--json',*flags], env=environment, capture_output=True, timeout=30, check=True)
        duration = round((time.monotonic()-start)*1000, 1)
        report = json.loads(child.stdout)
        sources = report['sources']
        failed = (sources['failed'] if isinstance(sources,dict) else [row for row in sources if not row['ok']])
        workers = report.get('workers', {'rows': []})
        worker_names = {row['origin'] for row in workers['rows']} | set(workers.get('healthy', []))
        fleet = report.get('fleet', {})
        timing = {}
        for line in child.stderr.splitlines():
            try:
                rows = json.loads(line).get('rows', [])
                timing.update({row['phase']: round(row['duration'], 1) for row in rows if row['phase'].startswith('tool.fleet.')})
            except (TypeError, ValueError):
                pass
        entry = dict(run=run, mode=mode, label=label, fullMs=duration, sources=sources['count'] if isinstance(sources,dict) else len(sources), failures=[row['id'] for row in failed], workers=len(worker_names), cache='cache' in fleet, keys=fleet.get('keys',{}).get('origins',0), phases=timing)
        if witness_root is not None:
            physical_after = receipts()
            entry["witnesses"] = {name: {"before":len(physical_before[name]), "after":len(found), "unchanged":sum(physical_before[name].get(slot)==stamp for slot,stamp in found.items())} for name,found in physical_after.items()}
        samples[label,mode].append(entry)
        print(json.dumps(entry), flush=True)
print(json.dumps({(mode if reference is None else f'{label}:{mode}'): dict(warmMedianMs=statistics.median(record['fullMs'] for record in rows[1:] or rows), complete=sum(not record['failures'] and record['workers']==16 and record['sources']==16 and record['cache'] for record in rows), noSourceErrors=sum(not record['failures'] and record['workers']==16 and record['sources']==16 for record in rows)) for (label,mode),rows in samples.items()}))
