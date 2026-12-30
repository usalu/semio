"""🧪️ Proves on a copy whether way-back.py catches m08's files that would go out over newer parts. Plays the puts of the held files of `bring-<m>/c.json` into an invented journal of m08 in a scratch store (other machines' journals and texts linked, read only), once naming the old base, once naming live's own version, with the scratch live already holding m08's text. Nothing real is written. Usage: way-back-proof.py <m08>"""
import json,os,shutil,subprocess,sys,time,glob,collections
m=sys.argv[1];H=os.path.expanduser('~/.local/share/semio/');U=H+'unsealed-2026-12-29/';R='/Users/ueli/Documents/semio/';X='/private/tmp/claude-501/s/140838677978/scratchpad/wayback/';shutil.rmtree(X,ignore_errors=True)
C=[e for e in json.load(open(U+f'bring-{m}/c.json')) if e['live'] and (e['reason'].startswith(('merges cleanly','clash','written before','only an older')) or 'another machine' in e['reason'])];A=json.load(open(U+f'bring-{m}/b.json'))[:400]
print(len(C),'files that must come back,',len(A),'clean edits that must stay')
os.makedirs(X+'store/origins');os.makedirs(X+'home/unsealed-2026-12-29')
for o in os.listdir('/Users/Shared/semio-store/v1/origins'):
    if o.startswith('g1-') and o!='g1-'+m: os.symlink('/Users/Shared/semio-store/v1/origins/'+o,X+'store/origins/'+o)
os.symlink('/Users/Shared/semio-store/v1/blobs',X+'store/blobs')
for n in('saved.tsv','earlier.tsv'): os.symlink(U+m+'.'+n,X+'home/unsealed-2026-12-29/'+m+'.'+n)
now=int(time.time()*1000);J={r['path']:r for r in json.load(open(U+m+'.judged.json'))}
for how in('old base','live as base'):
    d=X+'store/origins/g1-'+m+'/segments';shutil.rmtree(X+'store/origins/g1-'+m,ignore_errors=True);os.makedirs(d);shutil.rmtree(X+'live',ignore_errors=True)
    with open(d+'/1.jsonl','w') as f:
        for i,e in enumerate(C+A):
            b=(J.get(e['path'],{}).get('base') if how=='old base' and e in C else e['live']) or None
            f.write(json.dumps({"version":1,"hlc":f"{now+i}-000000-g1-{m}","operation":"put","path":e['path'],"sha256":e['sha256'],"bytes":1,"executable":False,"kind":"file",**({"base":b} if b else {})},ensure_ascii=False,separators=(',',':'))+'\n')
            t=X+'live/'+e['path'];os.makedirs(os.path.dirname(t),exist_ok=True);os.symlink(e['text'],t)
    t=open(U+'way-back.py').read().replace('H = os.path.expanduser("~/.local/share/semio/"); W = "/Users/ueli/Documents/semio/"; V = "/Users/Shared/semio-store/v1/"',f'H = {X+"home/"!r}; W = {X+"live/"!r}; V = {X+"store/"!r}');assert X in t;open(X+'w.py','w').write(t)
    for x in([],['--all'],['--all','--under','/']):
        r=subprocess.run(['python3','-I',X+'w.py','g1-'+m,str(now-1),U+m+'-risk.tsv',*x],capture_output=True,text=True)
        if r.returncode: print(r.stderr[-400:]);continue
        B={q[0] for q in json.load(open(X+f'home/unsealed-2026-12-29/{m}-back.json'))};print(how,'|',' '.join(x) or 'plain','| come back',sum(e['path'] in B for e in C),'of',len(C),'| clean edits put back by mistake',sum(e['path'] in B for e in A),'of',len(A),'| missed',collections.Counter(e['reason'][:40] for e in C if e['path'] not in B).most_common(4),flush=True)
