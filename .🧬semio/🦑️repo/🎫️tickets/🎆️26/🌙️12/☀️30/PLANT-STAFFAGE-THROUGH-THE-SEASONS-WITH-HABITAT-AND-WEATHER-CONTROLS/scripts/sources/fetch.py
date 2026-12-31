import json,glob,sys,os,hashlib,subprocess,re,html
root='/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation'
out=sys.argv[1]; os.makedirs(out,exist_ok=True)
urls=[]
for p in sorted(glob.glob(root+'/*/🌱️habitat/🔣️.json')):
    for r in json.load(open(p))['habitat']['references']:
        u=r.get('url')
        if u and u not in urls and not re.search(r'\.pdf($|\?)|resolveuid|/download/pdf/|hrcak|/api/|/resource/|biocache|occurrences',u,re.I): urls.append(u)
idx={}
for i,u in enumerate(urls):
    k=hashlib.md5(u.encode()).hexdigest()[:10]; f=f'{out}/{k}.txt'; idx[u]=k
    if os.path.exists(f): continue
    r=subprocess.run(['curl','-sSL','--compressed','--max-time','20','-A','Mozilla/5.0 (compatible; source-check)','-w','\n%%STATUS %{http_code} %{content_type}',u],capture_output=True)
    t=r.stdout.decode('utf-8','replace')
    body,_,st=t.rpartition('\n%STATUS ')
    if 'pdf' in st: body='PDF'
    body=re.sub(r'(?is)<(script|style|svg|nav)\b.*?</\1>',' ',body)
    body=re.sub(r'(?i)</(p|li|tr|div|h\d|dd|dt)>|<br\s*/?>','\n',body)
    body=html.unescape(re.sub(r'<[^>]+>',' ',body))
    body=re.sub(r'[ \t\r\xa0]+',' ',body); body=re.sub(r'\n\s*\n+','\n',body)
    open(f,'w').write(f'URL {u}\nSTATUS {st or r.returncode}\n{body}')
json.dump(idx,open(out+'/index.json','w'))
print(len(urls))
