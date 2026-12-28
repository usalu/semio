"""📬️ Tells a session that is about to save a file that a landing has just changed it.
Usage: landing-notice.py write <stage folder or name>...   after a landing: notes its paths with the time, for 30 minutes
       landing-notice.py check <path>...                   prints one line per path that was landed in that time; exit 1 when there is any
       landing-notice.py hook                              reads a hook call of Claude Code on stdin and answers with that line, once per session, path and landing; never blocks, never fails
The note is `.cache/f/landed-recent.json` of the checkout; an unreadable note counts as none."""
import hashlib,json,os,sys,tempfile,time
R=os.environ.get('LANDING_NOTICE_ROOT') or os.path.abspath(__file__).split('/.🧬semio/')[0];NOTE=os.path.join(R,'.cache/f/landed-recent.json');KEEP=30*60
def notes(now):
    try:
        with open(NOTE,encoding='utf8') as f:return {p:n for p,n in json.load(f).items() if 0<=now-n['at']<KEEP}
    except (OSError,ValueError,AttributeError,KeyError,TypeError):return {}
def write(stages,now):
    held=notes(now)
    for s in stages:
        folder=s if os.path.isdir(s) else os.path.expanduser('~/.local/share/semio/'+s)
        with open(os.path.join(folder,'stage.json'),encoding='utf8') as f:d=json.load(f)
        held.update({p:{'at':now,'stage':d['id']} for p in {*d['bases'],*(d.get('deletes') or [])}})
    os.makedirs(os.path.dirname(NOTE),exist_ok=True);part=f'{NOTE}.{os.getpid()}'
    with open(part,'w',encoding='utf8') as f:json.dump(held,f,ensure_ascii=False)
    os.replace(part,NOTE);print('noted',len(held),'paths')
def line(path,now):
    p=os.path.relpath(os.path.realpath(path if os.path.isabs(path) else os.path.join(R,path)),os.path.realpath(R)).replace(os.sep,'/');n=notes(now).get(p)
    if n is None:return None
    at=time.strftime('%H:%M:%S',time.localtime(n['at']))
    return p,n,f'{p} was changed by a landing at {at} ({n["stage"]}). Read it again before saving, or you take that change back. / {p} wurde um {at} durch eine Landung geändert ({n["stage"]}). Vor dem Speichern neu lesen, sonst nimmst du sie zurück.'
def hook(now):
    try:
        call=json.load(sys.stdin);path=call.get('tool_input',{}).get('file_path') or call.get('tool_input',{}).get('notebook_path');found=line(path,now) if path else None
        if not found:return
        p,n,text=found;mark=os.path.join(tempfile.gettempdir(),'landing-notice-'+hashlib.sha256(f"{call.get('session_id')}\0{p}\0{n['at']}".encode()).hexdigest()[:24])
        os.close(os.open(mark,os.O_CREAT|os.O_EXCL|os.O_WRONLY))
        print(json.dumps({'hookSpecificOutput':{'hookEventName':call.get('hook_event_name'),'additionalContext':text}},ensure_ascii=False))
    except Exception:return
if __name__=='__main__':
    mode,rest=(sys.argv[1] if len(sys.argv)>1 else ''),sys.argv[2:];now=time.time()
    if mode=='write' and rest:write(rest,now)
    elif mode=='check' and rest:
        hits=[h[2] for h in (line(p,now) for p in rest) if h];print('\n'.join(hits)) if hits else None;sys.exit(1 if hits else 0)
    elif mode=='hook':hook(now)
    else:print(__doc__);sys.exit(2)
