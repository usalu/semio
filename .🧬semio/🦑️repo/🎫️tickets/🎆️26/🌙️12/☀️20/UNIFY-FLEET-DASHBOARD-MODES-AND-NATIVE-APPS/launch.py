from pathlib import Path
import subprocess,os,time,json,urllib.request,sys
ticket=Path(__file__).parent
generated=ticket/'🗑️generated'
web=generated/'target/debug/semio'
origin='http://127.0.0.1:7820'
if any(k.startswith('SEMIO_DASHBOARD_') for k in os.environ):
    raise RuntimeError("unexpected inherited configuration")
with (generated/'worker.log').open('w') as log:
    server=subprocess.Popen([web,'web','127.0.0.1:7820'],stdin=subprocess.DEVNULL,stdout=log,stderr=log,start_new_session=True)
print('Worker PID',server.pid,flush=True)
(generated/'worker.pid').write_text(str(server.pid))
for _ in range(90):
    if server.poll() is not None:raise RuntimeError('Worker stopped')
    try:
        token=Path('.cache/dashboard/access').read_text()
        req=urllib.request.Request(origin+'/api/state',headers={'Authorization':'Bearer '+token})
        with urllib.request.urlopen(req,timeout=4) as r: state=json.load(r)
        if state['samples'] and state['nodes'][0].get('os'):
            print('Observed',len(state['samples']),'samples,',len(state['nodes'][0]['processes']),'processes',flush=True)
            break
    except (OSError,ValueError):pass
    time.sleep(.5)
else:raise RuntimeError("No sample")
subprocess.run(['swift',ticket/'open.swift'],check=True)
subprocess.run(['open',generated/'Fleet Preview.app'],check=True)
