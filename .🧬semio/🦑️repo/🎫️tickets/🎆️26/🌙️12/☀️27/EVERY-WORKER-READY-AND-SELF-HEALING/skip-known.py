"""⏭️ Drops from a new listing of a worker the files that an earlier copy already read with the same size and write time. Usage: skip-known.py <m02> <listing> <out>"""
import glob,json,os,sys
S=os.path.expanduser('~/.local/share/semio/');m,W,O=sys.argv[1:4];F=json.load(open(W))['files'];seen=set()
for f in glob.glob(S+m+'-unpublished-*/manifest.tsv')+glob.glob(S+m+'-unpublished-parts-*/*/manifest.tsv'):
    for l in open(f,encoding='utf-8').read().split('\n')[1:]:
        c=l.split('\t')
        if len(c)>6 and c[1]!='-': seen.add((c[0],int(c[2]),int(c[3])))
new={p:v for p,v in F.items() if (p,v[0],int(v[1])) not in seen};json.dump({"dirs":[],"files":new,"other":[],"errors":[],"left":{}},open(O,'w'),ensure_ascii=False);print(m,len(F),'files,',len(F)-len(new),'read before')
