"""🔬️ Runs a stage command and shows whether its overlay held the right bytes: the stage's own files at the start and at the end, and at the start also every other file of the build library and of the modules the stage touches against live (in a thread, the tests do not wait). A change macOS never reported hits exactly the files a stage does not touch.
Usage: python3 -I overlay-holds-stage.py <stage> <command…>   Sets SEMIO_REPO_CHANGES=off, so the overlay is compared file by file and not by the change journal, which can miss changes on this hub (29 December).
Exit: the command's own code when it is not 0; else 0 proven; 97 not proven (other stage bytes, stale files, no overlay named: a run on a worker counts so too, or the comparison failed); 98 not proven only because live moved after the overlay was taken, or because a file with other bytes was changed or touched in the overlay after the tests began (a stale file that a test touches looks the same, so it never counts as proven)."""
import hashlib,json,os,re,subprocess,sys,threading,time
R='/Users/ueli/Documents/semio/';L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build';SKIP={'node_modules','target','dist','__pycache__','.DS_Store'}
def sha(path):
    try:return hashlib.sha256(open(path,'rb').read()).hexdigest()
    except (FileNotFoundError,IsADirectoryError,NotADirectoryError):return None
def files(top,roots):
    found=set()
    for root in roots:
        for base,folders,names in os.walk(top+root):
            folders[:]=[f for f in folders if f not in SKIP and not os.path.islink(os.path.join(base,f))]
            found|={os.path.relpath(os.path.join(base,n),top) for n in names if n not in SKIP and not n.startswith('._')}
    return found
def changed(path):
    """Seconds of the last change of the file, or of its nearest folder when it is gone."""
    while not os.path.lexists(path): path=os.path.dirname(path)
    return os.lstat(path).st_ctime
def main():
    S=(sys.argv[1] if '/' in sys.argv[1] else os.path.expanduser('~/.local/share/semio/')+sys.argv[1]).rstrip('/')+'/';J=json.load(open(S+'stage.json'));gone=set(J.get('deletes') or []);own=set(J['bases'])|gone
    want={p:None if p in gone else sha(S+'tree/'+p) for p in own};roots=sorted({L}|{'/'.join(p.split('/')[:5]) for p in own if '/🔨️modules/' in p and not p.startswith(L.rsplit('/',1)[0]+'/') and p.count('/')>4})
    seen={};state={'overlay':None,'taken':None};lock=threading.Lock();say=lambda text:print('[overlay-check]',text,flush=True)
    def stage(when,top):
        wrong=[p for p,s in want.items() if sha(top+p)!=s];seen[when]=len(wrong)
        say(f"{when} {time.strftime('%H:%M:%S')}: {len(want)-len(wrong)} of {len(want)} files of the stage are byte for byte in {top}"+''.join('\n   DIFFERS '+p for p in wrong[:12]))
    def live(top,taken,begun):
        try:
            t=time.time();every=files(R,roots)|files(top,roots);rest=[p for p in sorted(every) if p not in own and sha(top+p)!=sha(R+p)]
            later=[p for p in rest if changed(R+p)>taken];written=[p for p in rest if p not in later and changed(top+p)>begun];stale=[p for p in rest if p not in later and p not in written]
            seen['stale'],seen['later'],seen['written']=len(stale),len(later),len(written);say(f"live: {len(every)} files compared in {time.time()-t:.0f} s: {len(stale)} stale, {len(later)} changed on live after the overlay was taken, {len(written)} changed or touched during the run")
            for name,rows in (('STALE',stale),('LIVE MOVED',later),('TOUCHED IN THE RUN',written)):
                for p in rows[:200]:say(f'   {name} {p}')
        except Exception as error:say(f'live: the comparison failed: {type(error).__name__}: {error}')
    run=subprocess.Popen(sys.argv[2:],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env={**os.environ,'SEMIO_REPO_CHANGES':'off'});thread=None
    for raw in run.stdout:
        line=raw.decode(errors='replace');sys.stdout.write(line);sys.stdout.flush();m=re.search(r'\[stage\] overlay (/\S+?)(?: \(|\s*$)',line)
        if m:state['overlay'],state['taken']=m[1].rstrip('/')+'/',time.time()
        if state['overlay'] and thread is None and re.search(r'\[stage\] (overlay up to date|testing \d+ file|type-checking \d+ file)',line):
            begun=time.time();stage('at the start',state['overlay']);thread=threading.Thread(target=live,args=(state['overlay'],state['taken'],begun));thread.start()
    code=run.wait()
    if state['overlay']:stage('at the end',state['overlay'])
    if thread:thread.join()
    bytes_=seen.get('at the start')==0 and seen.get('at the end')==0 and seen.get('stale')==0;proven=bytes_ and seen.get('later')==0 and seen.get('written')==0
    say(('PROVEN' if proven else 'NOT PROVEN, live moved or the run changed files' if bytes_ else 'NOT PROVEN')+f', command exit {code}');return code if code else 0 if proven else 98 if bytes_ else 97
if __name__=='__main__':sys.exit(main())
