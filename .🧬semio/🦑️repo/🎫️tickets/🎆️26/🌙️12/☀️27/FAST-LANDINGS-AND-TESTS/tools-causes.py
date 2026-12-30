"""🔎 Which changed files made this machine publish new tools: reads `promotions.jsonl` of every sealed entry. Reads only. Usage: python3 -I tools-causes.py [days]"""
import collections,glob,json,os,re,sys,time
B='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/⚡️cache/implementation/';days=float(sys.argv[1]) if len(sys.argv)>1 else 2;kinds=collections.Counter();only=collections.Counter();n=0;per={}
def kind(p):return 'test' if '🧪' in p or '.test.' in p else 'text' if p.endswith('.md') or '📖️texts' in p else 'schema or data' if p.endswith('.json') else 'code'
for f in sorted(glob.glob(B+'**/promotions.jsonl',recursive=True)):
    rows=[json.loads(l) for l in open(f,encoding='utf8') if l.strip()];rows=[r for r in rows if r['atMs']/1000>time.time()-days*86400];name=os.path.relpath(os.path.dirname(f),B);per[name]=(len(rows),sum(r['added']+r['removed']+r['changed'] for r in rows))
    for r in rows:
        ks={kind(p if isinstance(p,str) else p.get('path','')) for p in r.get('paths') or []};n+=1;kinds.update(ks);only['+'.join(sorted(ks)) or 'no path named']+=1
print('promotions',n,'in',days,'days');[print(' ',k,v) for k,v in only.most_common()];print('per entry (promotions, files moved):');[print(' ',k[-70:],v) for k,v in sorted(per.items(),key=lambda x:-x[1][0])[:16]]
