"""👁️ Waits until one stage is live and then watches g1-m08's own decision text: sum at once, every minute for 16 minutes, with running bookings and memory state from its published records. Rings at once when the text is no longer the own one: `live` (replaced by the landing) or `third` (somebody works there). Reads only. Usage: m08-after-landing.py <stage> <hours>"""
import base64,hashlib,json,os,subprocess,sys,time
st,hours=sys.argv[1],float(sys.argv[2]);R=os.path.expanduser('~/.local/share/semio/')+st;L=os.path.abspath(__file__).split('/.🧬semio/')[0]+'/';P='🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts';OWN='17fa6e313679';S='/Users/Shared/semio-store/v1/origins/g1-m08/'
def B(p):
    try:return open(p,'rb').read()
    except OSError:return None
def J(n):
    try:return json.load(open(S+n))
    except (OSError,ValueError):return {}
def live():
    try:return B(L+P) is not None and B(L+P)==B(R+'/tree/'+P)
    except OSError:return False
def look():
    try:r=subprocess.run(['repo','fleet','mesh','call','g1-m08','read','--json','--input='+json.dumps({'paths':[P]})],capture_output=True,text=True,timeout=100,cwd=L,env={**os.environ,'SEMIO_LANGUAGE':'en'});x=json.JSONDecoder().raw_decode(r.stdout[r.stdout.find('{'):])[0]['result']['rows'][0];return hashlib.sha256(base64.b64decode(x['base64'])).hexdigest()
    except (ValueError,KeyError,IndexError,subprocess.TimeoutExpired):return None
end=time.time()+hours*3600
while not live():
    if time.time()>end:print('time is up, not live');sys.exit()
    time.sleep(5)
t0=time.time();new=hashlib.sha256(B(L+P)).hexdigest();print(time.strftime('%T'),st,'is live',new[:12],flush=True)
while time.time()-t0<=16*60:
    h=look();g,m=J('grants.json'),J('memory.json');row=f"own bookings {g.get('count')} booked {g.get('bookedMegabytes')} MB | memory {m.get('level')} headroom {m.get('headroomMegabytes')} MB"
    print(time.strftime('%T'),'sum',(h or 'no answer')[:12],'|',row,flush=True)
    if h and not h.startswith(OWN):print('RING: g1-m08 no longer holds its own text:','it is live\'s new text' if h==new else 'a third text, somebody works there: touch nothing');sys.exit()
    time.sleep(60)
print(time.strftime('%T'),'16 minutes over, the own text stayed')
