"""✅️ Accepts the live overlay pool with one real `repo stage test`: waits while a promotion of the tools runs, starts the test, and ends it at once (only its own process tree) when the first line names an old `st-` overlay, which it sets aside; starts nothing after the given time. Usage: python3 -I pool-accept.py <latest start HH:MM> <first promotion pid>"""
import os,re,subprocess,sys,time
R='/Users/ueli/Documents/semio';D=os.path.dirname(os.path.abspath(__file__));LOG=D+'/🗑️generated/live-stage-test.log';latest,pid=sys.argv[1:3]
F='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🧪️tests/🟦️.ts'
alive=lambda p:subprocess.run(['ps','-p',p],capture_output=True).returncode==0
say=lambda *a:print(time.strftime('%H:%M:%S'),*a,flush=True)
for n in range(12):
    while pid and alive(pid) and time.strftime('%H:%M')<latest: time.sleep(3)
    if time.strftime('%H:%M')>=latest: say('too late to start');sys.exit(3)
    say('start',n+1)
    with open(LOG,'wb') as h: p=subprocess.Popen(['nice','-n','10','repo','stage','test',os.path.expanduser('~/.local/share/semio/blob-test-stage'),'--language=en','--',F],cwd=R,stdin=subprocess.DEVNULL,stdout=h,stderr=h,env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'},start_new_session=True)
    o=None
    while p.poll() is None and not o:
        time.sleep(1);t=open(LOG,errors='replace').read();o=re.search(r'\[stage\] overlay (\S+)',t)
    if not o: say('ended without an overlay, exit',p.returncode,t[-300:]);time.sleep(5);continue
    say('overlay',o[1])
    if '/pool-' in o[1]:
        say('exit',p.wait());print(open(LOG,errors='replace').read()[-4000:]);sys.exit(p.returncode)
    subprocess.run([sys.executable,'-I',D+'/stop-own-tree.py',str(p.pid)],capture_output=True)
    for s in('','.real','.sync.json'):
        if os.path.exists(o[1]+s): os.rename(o[1]+s,os.path.join(os.path.dirname(o[1]),f'trash-{time.time_ns()}-'+os.path.basename(o[1])+s))
    m=re.search(r'promotion \(process (\d+)\)|process (\d+)',t);pid=next((g for g in m.groups() if g),None) if m else None;say('old tools, stopped; next promotion',pid)
    if pid is None: time.sleep(20)
sys.exit(4)
