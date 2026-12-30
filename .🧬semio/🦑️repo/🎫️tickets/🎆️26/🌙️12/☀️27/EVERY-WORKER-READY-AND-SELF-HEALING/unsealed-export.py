"""📤️ Joins the manifests of all copies of one machine into `unsealed-2026-12-29/<machine>.saved.tsv`: path, checksum, write time there, checksum of live when compared, class, and where the text lies on the hub. The newest copy of a path wins; older contents of the same path go to `<machine>.earlier.tsv`. Checks every text against its checksum and names what looks cut off. Usage: unsealed-export.py <m01>"""
import glob,hashlib,json,os,sys
S=os.path.expanduser('~/.local/share/semio/');m=sys.argv[1];O=S+'unsealed-2026-12-29/';os.makedirs(O,exist_ok=True);rows={};wrong=[];cut=[]
folders=[d for d in glob.glob(S+m+'-unpublished-*')+glob.glob(S+m+'-unpublished-parts-*/*') if os.path.isfile(d+'/manifest.tsv')]
for d in folders:
    for l in open(d+'/manifest.tsv',encoding='utf-8').read().split('\n')[1:]:
        c=l.split('\t')
        if len(c)<7 or c[6]!='saved' or '/⚡️cache/' in c[0]: continue
        f=d+'/tree/'+c[0]
        if not os.path.isfile(f): wrong.append(c[0]);continue
        b=open(f,'rb').read()
        if hashlib.sha256(b).hexdigest()!=c[1]: wrong.append(c[0]);continue
        if len(b)==0 or b[-64:]==b'\0'*min(64,len(b)): cut.append(c[0])
        elif c[0].endswith('.json'):
            try: json.loads(b)
            except ValueError: cut.append(c[0])
        rows.setdefault(c[0],{})[c[1]]=(int(c[3]),c[4],c[5],f)
n=0
with open(O+m+'.saved.tsv.part'+str(os.getpid()),'w',encoding='utf-8') as o,open(O+m+'.earlier.tsv.part'+str(os.getpid()),'w',encoding='utf-8') as e:
    for q in(o,e): q.write('path\tsha256\tmtime_ms\tsha256_live\tclass\ttext\n')
    for p in sorted(rows):
        for i,(h,(t,v,k,f)) in enumerate(sorted(rows[p].items(),key=lambda x:-x[1][0])): (o if i==0 else e).write('\t'.join((p,h,str(t),v,k if i==0 else 'earlier',f))+'\n');n+=1
os.replace(O+m+'.earlier.tsv.part'+str(os.getpid()),O+m+'.earlier.tsv');os.replace(O+m+'.saved.tsv.part'+str(os.getpid()),O+m+'.saved.tsv')
print(m,len(folders),'copies,',len(rows),'files,',n,'contents; checksum wrong or missing:',len(wrong),wrong[:3],'; may be cut off:',len(cut));print('\n'.join('  '+x[-130:] for x in cut[:12]))
