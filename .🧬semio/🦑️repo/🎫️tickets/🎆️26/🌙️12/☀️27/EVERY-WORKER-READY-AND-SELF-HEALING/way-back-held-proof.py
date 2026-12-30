"""🧪️ The proof of way-back-held.py in the scratch store that way-back-proof.py left behind: both ways m08 could name a base. Usage: way-back-held-proof.py"""
import json,subprocess,os,collections,time
X='/private/tmp/claude-501/s/140838677978/scratchpad/wayback/';U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/')
C=[e for e in json.load(open(U+'bring-m08/c.json')) if e['live'] and (e['reason'].startswith(('merges cleanly','clash','written before','only an older')) or 'another machine' in e['reason'])];A=json.load(open(U+'bring-m08/b.json'))[:400];J={r['path']:r.get('base') for r in json.load(open(U+'m08.judged.json'))}
s=X+'store/origins/g1-m08/segments/1.jsonl';L=open(s).read().split('\n')[:-1]
for how in('live as base','old base'):
    if how=='old base':
        N=[]
        for l in L:
            r=json.loads(l);b=J.get(r['path']);r.pop('base',None)
            if b: r['base']=b
            N.append(json.dumps(r,ensure_ascii=False,separators=(',',':')))
        open(s,'w').write('\n'.join(N)+'\n')
    t=time.time();r=subprocess.run(['python3','-I','way-back-held.py','m08','13:00','--root',X+'store/','--live',X+'live/'],capture_output=True,text=True);print(how,r.stdout.strip()[:600],r.stderr[-300:],flush=True)
    B=set(json.load(open(X+'held-back.json')));print('   come back',sum(e['path'] in B for e in C),'of',len(C),'| clean edits put back by mistake',sum(e['path'] in B for e in A),'of',len(A),'| missed',collections.Counter(e['reason'][:40] for e in C if e['path'] not in B).most_common(4),round(time.time()-t),'s',flush=True)
