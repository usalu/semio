"""🔀️ Merges every file that paused-heal-leaves-deliberate-stops-stage shares with another stage by `git merge-file -p` on copies and parses the result; reads only, writes into a temporary folder."""
import json,os,subprocess,sys,tempfile
S=os.path.expanduser('~/.local/share/semio/');A=S+'paused-heal-leaves-deliberate-stops-stage/';mine=json.load(open(A+'stage.json'))['bases'];out=tempfile.mkdtemp()
for other in ['mesh-41-joined-stage','healer-collect-pause-stage','healer-check-before-replace-stage']:
    theirs=json.load(open(S+other+'/stage.json'))['bases']
    for p in sorted(set(mine)&set(theirs)):
        t=S+other+'/tree/'+p;r=subprocess.run(['git','merge-file','-p',A+'tree/'+p,A+'base/'+p,t],capture_output=True,cwd='/');f=out+'/m'+os.path.splitext(p)[1];open(f,'wb').write(r.stdout)
        parsed='-'
        if r.returncode==0 and p.endswith('.json'):
            try: json.loads(r.stdout);parsed='json ok'
            except ValueError as e: parsed='JSON BROKEN '+str(e)
        if r.returncode==0 and p.endswith('.mjs'): parsed='syntax ok' if subprocess.run(['node','--check',f],capture_output=True).returncode==0 else 'SYNTAX BROKEN'
        print(other,p.split('🧷️sidecars/')[1],'conflicts',r.returncode,parsed)
