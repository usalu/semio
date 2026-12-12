import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

TICKET = Path(__file__).resolve().parent
WORKSPACE = Path.cwd()
FOLDER = TICKET / '🗑️generated' / 'acceptance-1796883323589-b8a2d2b8'
OWNER = WORKSPACE / '.cache/f/runs/20261210T055821485Z-57319-6uf1vr'
RUNS = WORKSPACE / '.cache/f/runs'
HOLD = '20261210T055033209Z-23886-4x1e5d'
RENEWED_HOLD = '20261210T083420049Z-22396-g6f642'
PREVIOUS_WATCH = '20261210T064840966Z-90241-7c85y9'
ROLLOVER_WATCHES = {
    PREVIOUS_WATCH: 90241,
    '20261210T073324491Z-65880-vr1g37': 65880,
}
LOCK = TICKET / '🗑️generated' / 'bim-resume-5f47.owner'
CUT = '5f47d07cc8c22f8015836e29c9339a5df1602e97f4651a768741796f7ce87e32'
ROOT = '/Users/ueli/.lv/o/3f08/c/5f47d07cc8c2'
SHA = '97e3a50642a38ee5c3c4f60660eccf80dc07dc22778ba5ea13ce536bcd914ac9'
PROVENANCE = WORKSPACE / '.cache/b/r/m/components/runs/wbwmwz8/r/provenance/cargo-unit-provenance-release-87830402fd9b6c45048e75db60a7307f.json'
PREFIX = '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/'
PINS = [('99575249c8063c1326003b3b7fa7065c4674631d2870fce1d8d4f0aadb330844', PREFIX+'🦀️.rs'),('e97cb526ac45b15c885c110146dda09630cc942f5026a6c2e5df512f3496bb80', PREFIX+'🌿️gbxml/🦀️.rs')]
PHASES = {'house-gbxml':('house','gbxml',3072),'house-ifc':('house','ifc',3072),'house-glb':('house','glb',3072),'house-svg':('house','svg',3072),'house-bcf':('house','bcf',3072),'house-pdf':('house','pdf',3072),'house-viewer':('house-viewer',None,3072),'office':('office',None,3072),'demo-edited':('demo-edited',None,2048)}

def classify(state, failure, log, files):
    if state == 'running': return 'pending'
    if not failure: return 'other'
    if state not in ('failed','finished') or files or '[capacity] admitted command' in log: return 'failure'
    if any(not (line.startswith('[capacity] waiting ') or line in ('Waiting for capacity ledger.','Waiting for host recovery.') or line.startswith('Capacity execution failed')) for line in log.splitlines() if line): return 'failure'
    if not re.search(r'\[capacity\] waiting \d+s for command',log): return 'failure'
    if not re.search(r'Capacity execution failed.*command needs at least \d+ MB.*current effective limit.*stayed below the request for 180 s',log,re.S): return 'failure'
    return 'retry'

def plan():
    owner=json.loads((OWNER/'run.json').read_text())
    if owner.get('id')!='20261210T055821485Z-57319-6uf1vr' or owner.get('pid')!=57319: raise ValueError('Original managed owner identity mismatch')
    if owner.get('state')=='running': return {'state':'pending','retry':[],'failures':[]}
    if owner.get('state') not in ('failed','finished') or not isinstance(owner.get('exitCode'),int): raise ValueError('Terminal managed owner required')
    ownerlog=(OWNER/'output.log').read_text()
    if owner['exitCode']==0:
        if 'Acceptance passed; scenarios:' not in ownerlog or str(FOLDER) not in ownerlog: raise ValueError('Unbound successful acceptance')
        return {'state':'success','retry':[],'failures':[]}
    if json.loads((FOLDER/'receipt.json').read_text()).get('wasmSha256')!=SHA: raise ValueError('Original acceptance component changed')
    original=json.loads((FOLDER/'source-inputs.json').read_text())
    if any(original.get(path)!=digest for digest,path in PINS): raise ValueError('Original exporter evidence changed')
    failures=json.loads((FOLDER/'failures.json').read_text())
    if not isinstance(failures,list): raise ValueError('Closed acceptance failures required')
    retry=[]; real=[]
    for failure in failures:
        name=failure['scenario']
        if name not in PHASES or name in retry or name in real: raise ValueError('Unknown or repeated failed phase')
        phase=FOLDER/name
        log=FOLDER/(name+'.log')
        if ('Starting '+str(log)) not in ownerlog: raise ValueError('Unbound phase failure')
        result=classify(owner['state'],True,log.read_text(),sum(1 for _ in phase.iterdir())) if 'repo failed: {"code":2,"signal":null}' in failure.get('message','') else 'failure'
        (retry if result=='retry' else real).append(name)
    return {'state':'terminal','retry':retry,'failures':real}

def require_hold(run_id):
    run=RUNS/run_id
    state=json.loads((run/'run.json').read_text())
    record=json.loads((run/'output.log').read_text().splitlines()[0])
    if state.get('state')!='running' or state.get('id')!=run_id or record.get('status')!='held' or record.get('digest')!=CUT or record.get('sourceRoot')!=ROOT:
        raise RuntimeError('Exact independent source hold ended or changed')
    if time.time()*1000>=state['startedAtMs']+record['durationMinutes']*60_000:
        raise RuntimeError('Exact independent source hold expired')
    os.kill(state['pid'],0)
    os.kill(record['pid'],0)

def rollover_decision(state, exit_code, alive, lock, expired, launched):
    if state=='running' or alive: return 'wait'
    if state=='failed' and exit_code==1 and not lock and expired and not launched: return 'resume'
    return 'refuse'

def rollover_choice(arguments):
    if not arguments:
        return PREVIOUS_WATCH, ROLLOVER_WATCHES[PREVIOUS_WATCH]
    if len(arguments) != 1 or arguments[0] not in ROLLOVER_WATCHES:
        raise ValueError('Rollover requires an authenticated predecessor')
    predecessor, = arguments
    return predecessor, ROLLOVER_WATCHES[predecessor]

def wait_for_rollover(predecessor, pid):
    run=RUNS/predecessor
    deadline=time.monotonic()+3600
    while time.monotonic()<deadline:
        require_hold(RENEWED_HOLD)
        state=json.loads((run/'run.json').read_text())
        if state.get('id')!=predecessor or state.get('pid')!=pid:
            raise RuntimeError('Original replay controller identity changed')
        try:
            os.kill(pid,0)
            alive=True
        except ProcessLookupError:
            alive=False
        log=(run/'output.log').read_text()
        expired='TimeoutError: Resume watch reached its one-hour limit' in log
        launched=any(line.startswith('Starting ') or '"stage": "replayed"' in line for line in log.splitlines())
        decision=rollover_decision(state.get('state'),state.get('exitCode'),alive,LOCK.exists(),expired,launched)
        if decision!='wait':
            print(json.dumps({'rollover':decision,'predecessor':predecessor,'exitCode':state.get('exitCode')}),flush=True)
            return decision=='resume'
        time.sleep(20)
    raise TimeoutError('Original replay controller did not yield custody before the rollover deadline')

def main():
    mode, *arguments = sys.argv[1:] or ['--plan']
    if mode not in ('--plan','--wait','--watch','--rollover') or (arguments and mode != '--rollover'):
        raise ValueError('Use --plan, --wait, --watch or --rollover [verified predecessor]')
    hold=HOLD
    if mode=='--rollover':
        predecessor, pid = rollover_choice(arguments)
        print(json.dumps({'rollover':'waiting','predecessor':predecessor}),flush=True)
        if not wait_for_rollover(predecessor, pid): return
        hold=RENEWED_HOLD
        mode='--watch'
    result=plan();print(json.dumps(result),flush=True)
    if mode=='--plan' or result['state']=='success' or (mode=='--wait' and result['state']=='pending'): return
    with LOCK.open('x') as owned:
        owned.write(str(os.getpid()))
        try:
            deadline=time.monotonic()+3600
            while result['state']=='pending':
                require_hold(hold)
                try: os.kill(57319,0)
                except ProcessLookupError:
                    result=plan()
                    if result['state']=='pending': raise RuntimeError('Managed owner disappeared without terminal state')
                    break
                if time.monotonic()>=deadline: raise TimeoutError('Resume watch reached its one-hour limit')
                time.sleep(20)
                result=plan()
            print(json.dumps(result),flush=True)
            if result['state']=='success': return
            if not result['retry']:
                if result['failures']: raise RuntimeError('Original real or unclassified failures remain: '+', '.join(result['failures']))
                return
            replay_failures=[]
            for name in result['retry']:
                scenario,fmt,memory=PHASES[name]
                while True:
                    if plan()!=result: raise RuntimeError('Original acceptance evidence changed')
                    require_hold(hold)
                    if time.monotonic()>=deadline: raise TimeoutError('Resume watch reached its one-hour limit')
                    state=json.loads(subprocess.check_output(['repo','capacity','status','--json'],timeout=15))
                    evaluation=state['evaluation']
                    if state['host']['pressure']=='normal' and evaluation['headroomMegabytes']>=memory and evaluation['reachableMegabytes']>=memory: break
                    print(json.dumps({'phase':name,'stage':'waiting-capacity'}),flush=True);time.sleep(20)
                args=['repo','tools','exec','--light','bun','--',str(TICKET/'bim-acceptance-runner.mjs'),'--source-root',ROOT,'--source-cut',CUT,'--publication','source-cut','--url','http://127.0.0.1:16309','--provenance',str(PROVENANCE),'--component-sha256',SHA,'--ifc-reader','installed','--scenario',scenario]
                if fmt: args+=['--house-isolated',fmt]
                for digest,path in PINS: args+=['--source-sha256',digest+'='+path]
                phase_log=None
                with subprocess.Popen(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,bufsize=1) as child:
                    for line in child.stdout:
                        print(line,end='',flush=True)
                        if line.startswith('Starting '):
                            candidate=Path(line.removeprefix('Starting ').strip())
                            if candidate.name==name+'.log' and candidate.parent.parent==TICKET/'🗑️generated' and re.fullmatch(r'acceptance-\d+-[a-f0-9]{8}',candidate.parent.name): phase_log=candidate
                    code=child.wait()
                admission='unknown'
                if phase_log and phase_log.is_file():
                    phase_text=phase_log.read_text()
                    admission='admitted' if '[capacity] admitted command' in phase_text else 'not-proven'
                outcome={'phase':name,'stage':'replayed','exitCode':code,'admission':admission,'log':str(phase_log) if phase_log else None}
                print(json.dumps(outcome),flush=True)
                if code!=0: replay_failures.append(outcome)
            if replay_failures or result['failures']: raise RuntimeError('Unresolved acceptance failures: '+json.dumps({'original':result['failures'],'replayed':replay_failures}))
        finally: LOCK.unlink(missing_ok=True)
if __name__=='__main__': main()
