open(f'{S}/slow','w').close()
names=[f't/f{i:04}.ts' for i in range(1000)]
os.makedirs(f'{S}/a/t')
for i,p in enumerate(names):put('a',p,f'export const v={i};\n')
time.sleep(2)
text=''.join(json.dumps({"version":1,"path":p,"sha256":sha(read(f'{S}/a/{p}')),"base":sha('semio:created:v1\n'+p),"hlc":"created"},separators=(',',':'))+'\n' for p in names)
os.makedirs(f'{S}/a/.cache/f',exist_ok=True);open(f'{S}/a/.cache/f/reassert-queue.jsonl','a').write(text);t0=time.time()
count=lambda:sum(1 for p in names if os.path.exists(f'{S}/b/{p}'))
for at in (2,5,10,20,30):
 time.sleep(max(0,at-(time.time()-t0)));n=count();print(f'  {at} s after 1000 rows: {n} on b, {len(set(e["path"] for _,e in events() if e["path"].startswith("t/")))} journalled')
 if n==1000:break
es=[e for _,e in events() if e['path'].startswith('t/')]
print('  events',len(es),'distinct set ids',len(set(json.dumps((e.get('set') or {}).get('id') if isinstance(e.get('set'),dict) else e.get('set')) for e in es)),'| queue left:',len((cache('a','reassert-queue.jsonl') or '').splitlines()))
