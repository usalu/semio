"""🛰️ Waits until one stage is live, then watches for ten minutes whether the hub's relay service stays up: one process for three minutes without a new failed start counts as up. Reads only. Usage: relay-after-landing.py <stage> <hours>"""
import json,os,subprocess,sys,time
st,hours=sys.argv[1],float(sys.argv[2]);R=os.path.expanduser('~/.local/share/semio/')+st;L=os.path.abspath(__file__).split('/.🧬semio/')[0]+'/';LOG=os.path.expanduser('~/Library/Logs/semio-fleet-relay.log')
def B(p):
    try:return open(p,'rb').read()
    except OSError:return None
def live():
    try:return all(B(L+p) is not None and B(L+p)==B(R+'/tree/'+p) for p in json.load(open(R+'/stage.json'))['bases'])
    except (OSError,ValueError):return False
fails=lambda:(B(LOG) or b'').count(b'\nNo replica code starts')
def pid():
    r=subprocess.run(['launchctl','list'],capture_output=True,text=True).stdout
    return next((l.split('\t')[0] for l in r.split('\n') if l.endswith('tech.semio.fleet.relay')),'-')
end=time.time()+hours*3600
while not live():
    if time.time()>end:print('time is up, not live');sys.exit()
    time.sleep(10)
print(time.strftime('%T'),st,'is live; failed starts so far',fails(),flush=True)
stop=time.time()+600;last=(pid(),fails());since=time.time()
while time.time()<stop:
    time.sleep(5);now=(pid(),fails())
    if now!=last:print(time.strftime('%T'),'relay pid',now[0],'failed starts',now[1],flush=True);last=now;since=time.time()
    elif now[0]!='-' and time.time()-since>=180:print(time.strftime('%T'),'relay is UP: one process for 3 minutes, no new failed start');sys.exit()
print(time.strftime('%T'),'relay does NOT stay up; failed starts',fails())
