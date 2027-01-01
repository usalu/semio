"""🚚️ Waits until a stage is live, then prints each Mac when its tool was promoted after that moment, and at the end the Macs still missing. Reads the published records only. `promotedAtMs` follows one program of the tool (`⌨️command/🏃️task`), so a Mac printed here has promoted that program; the cured command itself is not tried. Usage: cure-reaches-every-mac.py <hours> <stage>"""
import glob,json,os,sys,time
L=os.path.abspath(__file__).split('/.🧬semio/')[0]+'/';S=os.path.expanduser('~/.local/share/semio/')+sys.argv[2]+'/';O='/Users/Shared/semio-store/v1/origins/';end=time.time()+float(sys.argv[1])*3600
def text(p):
    try:return open(p,'rb').read()
    except OSError:return None
def live():
    try:files=list(json.load(open(S+'stage.json'))['bases'])
    except(OSError,ValueError):return False
    return all(text(L+p) is not None and text(L+p)==text(S+'tree/'+p) for p in files)
while time.time()<end and not live():time.sleep(20)
if time.time()>=end:print('time is up, not live');sys.exit()
at=time.time();print(time.strftime('%T'),'live',flush=True);missing={f.split('/')[-2] for f in glob.glob(O+'g1-m*/promoted.json')};last=min(end,at+2*3600)
while missing and time.time()<last:
    for m in sorted(missing):
        try:d=json.load(open(O+m+'/promoted.json'))
        except(OSError,ValueError):continue
        if (d.get('promotedAtMs') or 0)/1000>at:print(time.strftime('%T'),m,'promoted',flush=True);missing.discard(m)
    time.sleep(30)
print('all promoted' if not missing else 'two hours after the landing still missing: '+', '.join(sorted(missing)))
