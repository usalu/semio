"""🔀️ `git merge-file -p` of healer-looks-again-stage with every stage named below, file by file, and a parse of the results; reads only."""
import json,os,subprocess,tempfile
S=os.path.expanduser('~/.local/share/semio/');A=S+'healer-looks-again-stage/';mine=json.load(open(A+'stage.json'))['bases'];out=tempfile.mkdtemp()
for other in ['healer-collect-pause-stage','paused-heal-leaves-deliberate-stops-stage','healer-check-before-replace-stage','mesh-41-joined-stage']:
    theirs=json.load(open(S+other+'/stage.json'))['bases']
    for p in sorted(set(mine)&set(theirs)):
        if mine[p] is None: print(other,p,'both new');continue
        r=subprocess.run(['git','merge-file','-p',A+'tree/'+p,A+'base/'+p,S+other+'/tree/'+p],capture_output=True,cwd='/');f=out+'/m'+os.path.splitext(p)[1];open(f,'wb').write(r.stdout);parsed='-'
        if r.returncode==0 and p.endswith('.json'):
            try: json.loads(r.stdout);parsed='json ok'
            except ValueError as e: parsed='JSON BROKEN '+str(e)
        if r.returncode==0 and p.endswith('.mjs'): parsed='syntax ok' if subprocess.run(['node','--check',f],capture_output=True).returncode==0 else 'SYNTAX BROKEN'
        print(other,p.split('🚑️healer/')[-1],'conflicts',r.returncode,parsed)
