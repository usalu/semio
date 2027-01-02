"""🔏️ Writes the readAndJoined entries for the lock files of a stage: a lock is written by Cargo from the manifests, so what counts in another Mac's lock is only which packages it names that ours does not. Compares every own lock text the last look found, package by package with version, and writes the difference as the entry. Entries of other files stay. Usage, from the checkout root: python3 -I record-locks-read.py <stage>-stage <output of own-texts.py>"""
import glob,hashlib,json,os,re,sys,time
st,dry=sys.argv[1:3];S=os.path.expanduser('~/.local/share/semio/');D=S+st+'/';d=json.load(open(D+'stage.json',encoding='utf8'));P=lambda t:{(re.search(r'name = "(.*)"',x)[1],re.search(r'version = "(.*)"',x)[1]) for x in t.split('[[package]]')[1:]}
if d['readAndJoined'].get('list') if d.get('readAndJoined') else False:sys.exit('the record is a list of its own')
T=(d.get('readAndJoined') or {}).get('texts',[]);N=[]
for l in open(dry,encoding='utf8'):
    m=re.match(r'OWN TEXT, NEVER SENT: (g1-m\d\d) \| ([0-9a-f]{12}) \|',l);p=l.rstrip('\n').split(' | ')[-1]
    if not m or not p.endswith('Cargo.lock'):continue
    f=next((x for g in(S+'own-texts-secured/'+m[1]+'/'+m[2]+'*',S+'own-texts-secured/*/'+m[2]+'*','/Users/Shared/semio-store/v1/blobs/'+m[2][:2]+'/'+m[2]+'*') for x in glob.glob(g) if re.fullmatch('[0-9a-f]{64}',os.path.basename(x))),None)
    if not f:sys.exit('no secured copy of '+m[2])
    b=open(f,'rb').read();q=hashlib.sha256(b).hexdigest();assert q==os.path.basename(f);a=P(b.decode());c=P(open(D+'tree/'+p,encoding='utf8').read());o=sorted(a-c);own=[n for n,_ in o if n.startswith(('semio','pack'))];ext=[n+' '+v for n,v in o if not n.startswith(('semio','pack'))]
    N.append({'machine':m[1],'path':p,'sha256':q,'carried':f'{len(a&c)} of {len(a)} packages','leftOut':('read, secured, not carried: a lock follows the manifests; only there: '+', '.join(own+ext)) if o else 'nothing'});print(m[1],m[2],len(a&c),'of',len(a),'| own only there:',len(own),own[:6],'| outside packages only there:',ext[:6])
K={(t['machine'],t['path'],t['sha256']) for t in N};d['readAndJoined']={'by':'live-is-whole, '+time.strftime('%d %B %Y, %H:%M'),'texts':[t for t in T if (t['machine'],t['path'],t['sha256']) not in K]+N};json.dump(d,open(D+'stage.json','w',encoding='utf8'),ensure_ascii=False,indent=1);print(len(d['readAndJoined']['texts']),'entries in all')
