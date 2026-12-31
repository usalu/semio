"""⛓️ Waits until every named stage is live, in any order, and prints each one when all its files equal live (a later stage of the chain may already have changed a shared file: then the stage counts once live holds that later text). Reads the stage folders anew each time, so a stage laid anew counts with its new text. Usage: chain-live.py <hours> <stage>…"""
import json,os,sys,time
R=os.path.expanduser('~/.local/share/semio/');L=os.path.abspath(__file__).split('/.🧬semio/')[0]+'/'
def B(p):
    try:return open(p,'rb').read()
    except OSError:return None
S=sys.argv[2:];seen=set();end=time.time()+float(sys.argv[1])*3600
def live(i):
    try:files=list(json.load(open(R+S[i]+'/stage.json'))['bases'])
    except (OSError,ValueError):return False
    return all(B(L+p) is not None and B(L+p) in [B(R+s+'/tree/'+p) for s in S[i:]] for p in files)
while time.time()<end and len(seen)<len(S):
    for i,s in enumerate(S):
        if s not in seen and live(i):seen.add(s);print(time.strftime('%d. %T'),s,'is live',flush=True)
    time.sleep(30)
print('all live' if len(seen)==len(S) else 'time is up, missing: '+', '.join(s for s in S if s not in seen))
