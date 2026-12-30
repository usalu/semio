from pathlib import Path
import subprocess,os,time,json,urllib.request,signal
generated=Path(__file__).parent/'🗑️generated'
web=generated/'target/debug/semio'
update=generated/'style-target/debug/semio'
pidfile=generated/'worker.pid'
pid=int(pidfile.read_text())
address='127.0.0.1:7820'
def state():
    auth='Bearer '+Path('.cache/dashboard/access').read_text().strip()
    req=urllib.request.Request('http://'+address+'/api/state',headers={'Authorization':auth})
    with urllib.request.urlopen(req,timeout=5) as response:
        return json.load(response)
assert subprocess.check_output(['ps','-p',str(pid),'-o','command='],text=True).strip()==f'{web} web {address}'
assert not state()['servers'] and update.is_file()
assert not any(k.startswith('SEMIO_DASHBOARD_') for k in os.environ)
os.kill(pid,signal.SIGTERM)
for n in range(120):
    try: os.kill(pid,0)
    except ProcessLookupError: break
    time.sleep(.1)
else: raise RuntimeError('Worker still active')
os.replace(update,web)
with (generated/'worker.log').open('w') as log:
    server=subprocess.Popen([web,'web',address],stdin=subprocess.DEVNULL,stdout=log,stderr=log,start_new_session=True)
pidfile.write_text(str(server.pid))
for _ in range(60):
    if server.poll() is not None: raise RuntimeError('Worker stopped')
    try:
        if state()['samples']:
            print('Worker running',server.pid)
            break
    except OSError: pass
    time.sleep(.25)
else: raise RuntimeError('Health check failed')
