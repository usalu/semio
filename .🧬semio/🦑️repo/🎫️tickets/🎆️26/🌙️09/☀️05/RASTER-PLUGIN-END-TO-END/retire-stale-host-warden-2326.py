from pathlib import Path
import json,os,signal,subprocess,time

directory=Path('/Users/ueli/Library/Caches/semio/host-capacity/warden')
lock_file=directory/'lock.json'
state_file=directory/'state.json'
pid=72185
birth='Fri Dec 18 19:32:33 2026'
entry=Path('🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⌨️main/🟦️.ts').resolve()
def owner():
    observed=subprocess.run(['ps','-p',str(pid),'-o','lstart=,command='],capture_output=True,text=True,timeout=5)
    return observed.stdout.strip()

def stale_exact_owner():
    lock=json.loads(lock_file.read_text())
    state=json.loads(state_file.read_text())
    assert lock['pid']==state['pid']==pid and lock['start']==birth
    assert state['mode']=='enforce' and time.time()-state['atMs']/1000>3600
    assert not state['suspended'] and not list((directory/'suspensions').glob('*'))
    record=owner()
    assert record.startswith(birth+' ') and str(entry) in record and record.endswith('--handover 69050 --ready-fd 3')
    assert subprocess.run(['pgrep','-P',str(pid)],capture_output=True,text=True,timeout=5).returncode==1

stale_exact_owner()
os.kill(pid,signal.SIGTERM)
print('Sent SIGTERM to authenticated stale Warden',pid,flush=True)
ends=time.monotonic()+20
while time.monotonic()<ends and owner().startswith(birth+' '):
    time.sleep(1)
print('Exact previous Warden still exists',owner().startswith(birth+' '),flush=True)

