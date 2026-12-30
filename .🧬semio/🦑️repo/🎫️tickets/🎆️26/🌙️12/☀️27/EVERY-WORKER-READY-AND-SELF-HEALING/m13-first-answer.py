"""🛟️ Waits for g1-m13 and saves its likely own unsent edits as soon as it answers for the first time, before its sync replaces anything; reads the worker only. Asks one small `ping` every 20 s; then: (1) recently written folders known from the last fleet listing and code first, (2) the whole tree, (3) likely own edits copied after every step. Writes `m13-answered.txt` at the first answer and ends itself then with EVENT, so that the caller hears it; the saving goes on in the background (`m13-save.sh`)."""
import json,os,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));Q=os.path.expanduser('~/.local/share/semio/hub-slots/');env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'};m=sys.argv[1] if len(sys.argv)>1 else 'g1-m13';t0=time.time();shown=0;n=0
import fcntl
lock=open(os.path.expanduser('~/.local/share/semio/')+m+'-first-answer.lock','w')
try: fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
except BlockingIOError: print('another watcher for',m,'runs already');sys.exit(3)
while time.time()-t0<30*86400:
    n+=1
    try:
        t=subprocess.run(['repo','fleet','mesh','call',m,'ping','--json','--language=en'],capture_output=True,timeout=45,env=env,cwd='/Users/ueli/Documents/semio').stdout.decode(errors='replace');a=json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]
        if a.get('ok') is not False and a.get('result') is not None:
            open(T+'/'+m[3:]+'-answered.txt','a').write(time.strftime('%d. %H:%M:%S')+' '+json.dumps(a['result'])[:300]+'\n')
            subprocess.Popen(['zsh',T+'/m13-save.sh',m[3:]],stdout=open(T+f'/🗑️generated/{m[3:]}-save.log','a'),stderr=subprocess.STDOUT,start_new_session=True)
            print(time.strftime('%H:%M:%S'),'EVENT',m,'ANSWERS; saving started',json.dumps(a['result'])[:300]);sys.exit()
        why=str(a)[:160]
    except Exception as e: why=type(e).__name__+' '+str(e)[:80]
    if time.time()-shown>3600: shown=time.time();print(time.strftime('%d. %H:%M:%S'),n,'tries, no answer:',why,flush=True)
    time.sleep(20)
