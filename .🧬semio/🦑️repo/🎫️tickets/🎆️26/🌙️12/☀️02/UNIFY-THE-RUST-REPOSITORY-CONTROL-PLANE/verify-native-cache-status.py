"""🧪 Compare real public cache status with the retained implementation and an independent budget oracle."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / '🗑️generated'
ROOT = next(parent for parent in TICKET.parents if (parent / 'Cargo.toml').is_file())
LIBRARY = ROOT / '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'
LEDGER = LIBRARY / '⚡️caching/💾️storage/🧾️ledger'
MACHINE = LEDGER / '🎚️machine'
HEADROOM = LIBRARY / '⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🧬️schema/🔣️.json'


def invoke(binary, args, label, expected_native, leaf=False):
    command = [binary, str(ROOT), args[0].split("=", 1)[1], *args[2:]] if leaf else [binary, *args]
    completed = subprocess.run(command, cwd=ROOT, env=dict(os.environ, SEMIO_REPO_PROFILE='1'), capture_output=True, timeout=90)
    (GENERATED / f'cache-{label}.stdout').write_bytes(completed.stdout)
    (GENERATED / f'cache-{label}.stderr').write_bytes(completed.stderr)
    if completed.returncode != 0:
        raise AssertionError((label, completed.returncode, completed.stderr.decode(errors='replace')[-2500:]))
    if expected_native and not leaf:
        assert b'cache_status::try_run' in completed.stderr, (label, completed.stderr.decode(errors='replace')[-2500:])
    return completed.stdout.decode()


def scalar_rows(report):
    fields = ('usedBytes', 'capacityBytes', 'hostAllocatedBytes', 'reclaimableBytes', 'recordedAtMs')
    return [{key: value for key, value in row.items() if key not in fields} for row in report['partitions']]


def plan_witness(report, label):
    policy = json.loads((MACHINE / '🔣️policy.json').read_text())
    policy['admission'] = json.loads(HEADROOM.read_text())['definitions']['Policy']['const']
    machine = report['machine']
    capacity = os.statvfs(report['workspace'])
    if not machine['pressureBytes']:
        return False
    free = machine['reserveBytes'] - machine['pressureBytes']
    uses = []
    for row in report['partitions']:
        if row['kind'] != 'partition':
            continue
        try:
            allocated = (Path(row['directory']) / 'fixed.dmg').stat().st_blocks * 512
        except FileNotFoundError:
            allocated = None
        uses.append({'id': row['id'], 'usedBytes': row['usedBytes'] or 0,
                     'envelopeBytes': row['envelopeBytes'] if row['envelopeBytes'] is not None else row['capacityBytes'],
                     'evictableBytes': None, 'allocatedBytes': allocated})
    protection = sum(row['usedBytes'] or 0 for row in report['partitions'] if row['kind']=='control' and row['owner']=='fleet')
    loose = sum(root['usedBytes'] for root in report['roots'])
    uses.append({'id':'loose','usedBytes':loose,'envelopeBytes':None,'evictableBytes':max(0,loose-protection),'allocatedBytes':None})
    host = capacity.f_frsize * capacity.f_blocks
    policy['cases'] = [{'totalBytes': machine['totalBytes'], 'hostFreeBytes':free, 'hostTotalBytes':host, 'uses':uses}]
    path = GENERATED / f'cache-{label}-oracle-input.json'
    path.write_text(json.dumps(policy))
    oracle = subprocess.run([sys.executable, '-I', MACHINE / '🧪️tests/🐍️.py', path], capture_output=True, check=True, timeout=10)
    [expected] = json.loads(oracle.stdout)
    footprint = sum(max(next((item for item in (row['allocatedBytes'],row['envelopeBytes']) if item is not None),0),row['usedBytes']) for row in uses)
    ceiling = min(machine['totalBytes'], max(policy['alignBytes'], host*policy['hostSharePercent']//100//policy['alignBytes']*policy['alignBytes']))
    expected.update(footprintBytes=footprint,overBytes=max(0,footprint-ceiling))
    expected = {key:value for key,value in expected.items() if key not in ('footprintBytes','overBytes')}
    for key,value in expected.items():
        assert machine[key] == value, (label,key,machine[key],value)
    assert abs(machine['footprintBytes'] - footprint) <= 64 * 1024**2
    return True


def main():
    candidate = str(Path(sys.argv[1]).resolve())
    leaf = '--leaf' in sys.argv
    retained = next((arg for arg in sys.argv[2:] if not arg.startswith('--')), shutil.which('repo'))
    for scope in (['--area=rust'], ['--area=fleet-state,retired'], []):
        key = scope[0].split('=')[-1].replace(',','-') if scope else 'all'
        args = ['--lang=en','cache','status','--json','--budget=48GiB',*scope]
        baseline = json.loads(invoke(retained,args,f'{key}-retained',False))
        native = json.loads(invoke(candidate,args,f'{key}-native',True,leaf))
        assert scalar_rows(native)==scalar_rows(baseline), (key,scalar_rows(native),scalar_rows(baseline))
        for field in ('version','workspace','roots'):
            assert native[field]==baseline[field], (key,field,native[field],baseline[field])
        assert [row['id'] for row in native['areas']]==[row['id'] for row in baseline['areas']], key
        assert native['machine']['source']==baseline['machine']['source']=='argument'
        assert native['machine']['totalBytes']==baseline['machine']['totalBytes']==48*1024**3
        print(json.dumps({'scope':key,'mounted':sum(row['state']=='mounted' for row in native['partitions']),
            'partitions':len(native['partitions']),'areas':len(native['areas']),'retired':len(native['retired']),
            'undeclared':len(native['undeclared']),'rationalOracle':plan_witness(native,key)}),flush=True)
    texts = json.loads((LEDGER/'📖️texts/🔣️.json').read_text())['messages']
    for language in ('en','de'):
        args=[f'--lang={language}','cache','status','--area=rust']
        baseline=invoke(retained,args,f'text-{language}-retained',False).splitlines()
        native=invoke(candidate,args,f'text-{language}-native',True,leaf).splitlines()
        assert native[:3]==baseline[:3], (language,native[:3],baseline[:3])
        assert native[0]==texts['status.title'][language].replace('{root}',str(ROOT))
        assert sum(line.startswith('  rust') for line in native)==2
        assert any(line.startswith(texts['machine.title'][language].split('{',1)[0]) for line in native)
        print(json.dumps({'language':language,'lines':len(native)}),flush=True)


if __name__ == '__main__':
    main()
