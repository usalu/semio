"""🤝 Follows the light watch: a sending that takes lines of ANOTHER machine back is joined by the common older text and landed, if it joins without a conflict; manifests, locks, tool and sync files, and the browser store's main file are only named."""
import os,re,subprocess,sys,time
os.chdir('/Users/ueli/Documents/semio');W=os.path.expanduser('~/.local/share/semio/watch-2026-12-29.log');H=os.path.expanduser('~/.local/share/semio/')
D='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/';J=os.path.dirname(os.path.abspath(__file__))+'/rival-join.py'
E={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off','SEMIO_LAND_REMOTE':'never'};end=time.time()+float(sys.argv[1]);f=open(W,encoding='utf8',errors='replace');f.seek(0,2)
R=re.compile(r'^\S+ CASE (m\d\d) \S+ ([0-9a-f]{10}) over ([0-9a-f]{10}) (g1-\S+) (.+?) \| (RIVAL|UNCLEAR).*lines lost (\d+), new (\d+)')
NO=('Cargo.toml','Cargo.lock','package.json','📋️project.json','🤝️shared-worktree','🦑️repo/🔨️modules/','🏃️process/','🌐️browser-store/🟦️.ts');n=int(time.time())%100000
say=lambda *a:print(time.strftime('%T'),*a,flush=True)
while time.time()<end:
    l=f.readline()
    if not l:time.sleep(3);continue
    m=R.match(l)
    if not m or int(m[7])==0 or m[4]=='g1-'+m[1]:continue
    p=m[5]
    if any(x in p for x in NO):say('FOR A READER',m[1],'over',m[4],'lost',m[7],p[-120:],m[2],m[3]);continue
    n+=1;s=f'auto-rival-{n}-stage'
    for k in range(14):
        o=subprocess.run(['python3','-I',J,m[2],m[3],s,'--write'],capture_output=True,text=True);t=o.stdout
        if 'stage written' not in t and 'live is another' in t and k<4:time.sleep(15);continue
        if 'stage written' not in t:say('NOT JOINED',m[1],'over',m[4],'lost',m[7],p[-110:],m[2],m[3],'|',(re.findall(r'conflicts \d+|no common text found|live is \S+ ?\S*',t+o.stderr) or ['?'])[-1]);break
        a=subprocess.run(['python3','-I',D+'apply-stage.py',s,'--unsent-read','--write'],env=E,capture_output=True,text=True).stdout
        if ' LIVE True ' in a:
            time.sleep(75);q=subprocess.run(['python3','-I',D+'published.py',s,'--minutes=2'],env=E,capture_output=True,text=True).stdout.strip().split('\n')[-1]
            say('JOINED',m[1],'and',m[4],'lost would have been',m[7],p[-100:],'|',re.sub(r'^.*published','published',q)[:70]);break
        time.sleep(30 if 'lead nowhere [(' in a else 4)
    else:say('NOT LANDED',p[-110:],a[-150:].replace('\n',' '))
