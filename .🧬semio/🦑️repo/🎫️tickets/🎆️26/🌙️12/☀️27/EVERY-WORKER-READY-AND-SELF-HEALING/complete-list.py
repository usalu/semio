"""🧾️ Adds the rows of change-sets' `g1-<m>.edits.json` whose text lies in `texts/` to `<m>.saved.tsv`, so that the list is whole when it takes the place of the edits file. Newest text of a path first, older ones in `<m>.earlier.tsv`. Hub files only. Usage: complete-list.py <m22>"""
import collections,json,os,sys
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');m=sys.argv[1];e=U+'g1-'+m+'.edits.json';s=U+m+'.saved.tsv'
if not os.path.exists(e): sys.exit(0)
Q=collections.defaultdict(dict);no=collections.Counter()
for p,v in json.load(open(e))['rows'].items():
    x=U+'texts/'+v['sha256']
    if os.path.exists(x): Q[p][v['sha256']]=(int(v['mtimeMs']),v.get('live') or '-','live-other' if v.get('live') else 'only-there',x)
    else: no[v['state']]+=1
H='path\tsha256\tmtime_ms\tsha256_live\tclass\ttext';g=U+m+'.earlier.tsv';L=[l for f in(s,g) if os.path.exists(f) for l in open(f,encoding='utf-8').read().split('\n')[1:]]
for l in L:
    c=l.split('\t')
    if len(c)>5: Q[c[0]][c[1]]=(int(c[2]),c[3],'only-there' if c[3]=='-' else 'live-other',c[5])
with open(s+'.part','w',encoding='utf-8') as o,open(g+'.part','w',encoding='utf-8') as z:
    o.write(H+'\n');z.write(H+'\n')
    for p in sorted(Q):
        for i,(h,(w,v,k,f)) in enumerate(sorted(Q[p].items(),key=lambda x:-x[1][0])): (o if i==0 else z).write('\t'.join((p,h,str(w),v,k if i==0 else 'earlier',f))+'\n')
os.replace(g+'.part',g);os.replace(s+'.part',s);print(m,'whole list:',len(Q),'files,',sum(map(len,Q.values())),'texts; edits rows without a text on the hub:',dict(no))
