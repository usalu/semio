"""🌳 Observe fresh public capacity grants running inside another holder's base tree."""
import hashlib,json,os,subprocess,sys,tempfile,time
from pathlib import Path
t=Path(__file__).resolve().parent;g=t/'🗑️generated'
w=next(p for p in t.parents if (p/'Cargo.toml').exists());exe=Path(sys.argv[1]).resolve()
def start(scope,mode):
    cli=[exe,'--repo',w,'--lang=en']
    env={k:v for k,v in os.environ.items() if not k.startswith(('SEMIO_HOST_CAPACITY','SEMIO_AGENT_SESSION','SEMIO_RUN_','SEMIO_SCHEDUL'))}
    env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(scope/'gate'),SEMIO_HOST_CAPACITY_PRIORITY='interactive',SEMIO_TOOL_REPO=str(exe),SEMIO_SCHEDULER_DIRECTORY=str(scope/'scheduler'),SEMIO_AGENT_SESSION_DIRECTORY=str(scope/'sessions'))
    return subprocess.Popen([*cli,'capacity','run','--memory=256','--cpu=1','--',*cli,'tools','exec','--light','python','--',__file__,exe,scope,mode],env=env,cwd=scope)
if len(sys.argv)>2:
    scope=Path(sys.argv[2]);mode=sys.argv[3]
    subprocess.run([exe,'--attach-capacity-process-v1',str(os.getpid())],check=True)
    marker=scope/(mode+'.tmp');marker.write_text(os.environ['SEMIO_HOST_CAPACITY_GRANT']);marker.replace(scope/mode)
    if mode=='outer':
        child=start(scope,'inner')
        try:sys.exit(child.wait(timeout=240))
        finally:
            if child.poll() is None:child.terminate();child.wait(timeout=5)
    memory=bytearray(64*1048576)
    for i in range(0,len(memory),4096):memory[i]=1
    end=time.monotonic()+100
    while not (scope/'stop').exists() and time.monotonic()<end:time.sleep(.05)
    sys.exit(0)
with tempfile.TemporaryDirectory(prefix='base-',dir=g) as scratch:
    scope=Path(scratch);gate=scope/'gate'
    subprocess.run([g/'capacity-lock-actor','--init',gate],check=True,stdout=subprocess.DEVNULL)
    owner=start(scope,'outer');facts={};seen=None;trace=[];single=bool(os.environ.get('SEMIO_VERIFY_SINGLE_CREDIT'))
    try:
        end=time.monotonic()+225
        while owner.poll() is None and time.monotonic()<end:
            if (scope/'inner').is_file():
                ids=[(scope/name).read_text() for name in ('outer','inner')]
                try: rows=[json.loads((gate/'grants'/(id+'.json')).read_text()) for id in ids]
                except FileNotFoundError:break
                event=[(row['revision'],row.get('observedMegabytes')) for row in rows]
                if not trace or trace[-1]!=event:trace.append(event)
                if seen is None:seen=[row['revision'] for row in rows]
                values=[row.get('observedMegabytes') or 0 for row in rows]
                one_confirmed=sum(value>55 for value in values)==1 and sum(value>0 for value in values)==1 and all(row['revision']>=start+2 for row,start in zip(rows,seen))
                duplicate=all(value>55 for value in values)
                if duplicate or single and one_confirmed:
                    chain=[rows[1]['pid']]
                    while chain[-1]>1 and len(chain)<64:
                        parent=subprocess.check_output(['ps','-o','ppid=','-p',str(chain[-1])],text=True).strip()
                        if not parent:break
                        chain.append(int(parent))
                    facts=dict(ancestry=chain,physicallyNested=rows[0]["pid"] in chain,holderPids=[row['pid'] for row in rows],observedMiB=[row['observedMegabytes'] for row in rows],observedTree=[row.get('observedTree') for row in rows],distinctGrants=ids[0]!=ids[1]);break
            time.sleep(.1)
        (scope/'stop').touch();code=owner.wait(timeout=12)
        receipt=dict(trace=trace,sha256=hashlib.file_digest(exe.open('rb'),'sha256').hexdigest(),exit=code,**facts)
        print(json.dumps(receipt));(g/'routes'/('nested-base-'+receipt['sha256'][:12]+'.json')).write_text(json.dumps(receipt,indent=2))
        if single:
            import sqlite3
            check=json.loads((w/'🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚪️gate/nested-base-credit.json').read_bytes())
            with sqlite3.connect(':memory:') as db:
                count,total,peak=db.execute('select count(value),sum(value),max(value) from json_each(?)',(json.dumps(receipt['observedMiB']),)).fetchone()
            assert receipt['physicallyNested'] and receipt['distinctGrants'] and code==0 and total==peak and check['minimumCreditedOwners']<=count<=check['maximumCreditedOwners'],receipt
    finally:
        (scope/'stop').touch()
        if owner.poll() is None:owner.terminate();owner.wait(timeout=7)
