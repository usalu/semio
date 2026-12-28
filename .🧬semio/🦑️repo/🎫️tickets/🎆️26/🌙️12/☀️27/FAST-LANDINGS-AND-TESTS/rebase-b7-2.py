"""🧩️ Prepares a copy of b7-2 for rebase-stages.py: the two files whose text conflicts with live are resolved by naming both sides; everything else is left to the script. Usage: python3 -I rebase-b7-2.py <stage name>"""
import hashlib,json,os,re,subprocess,sys,tempfile
S=os.path.expanduser('~/.local/share/semio/')+sys.argv[1]+'/';R='/Users/ueli/Documents/semio/';d=json.load(open(S+'stage.json'));sha=lambda b:hashlib.sha256(b).hexdigest()
def one(end,resolve):
    p=[x for x in d['bases'] if x.endswith(end)];assert len(p)==1,p;p=p[0];o=open(R+p,'rb').read()
    if sha(o)==d['bases'][p]: print('already on live',end);return
    with tempfile.TemporaryDirectory() as t:
        for k,f in (('o',R+p),('b',S+'base/'+d['bases'][p]),('t',S+'tree/'+p)): open(t+'/'+k,'wb').write(open(f,'rb').read())
        m=subprocess.run(['git','merge-file','-p','--diff3',t+'/o',t+'/b',t+'/t'],capture_output=True)
    assert m.returncode==1,(end,m.returncode);s=re.sub(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',lambda x:resolve(*x.groups()),m.stdout.decode(),flags=re.S)
    assert '<<<<<<<' not in s;open(S+'base/'+sha(o),'wb').write(o);open(S+'tree/'+p,'w',encoding='utf8').write(s);d['bases'][p]=sha(o);print('resolved',end)
def host(o,b,t):
    a,c=o.split('\n'),t.split('\n');assert len(a)==len(c)==3 and a[1]==b.split('\n')[1];return a[0]+'\n'+c[1]+'\n'
def paths(o,b,t):
    k='tokens:readonly RustTokenV1[]=rustTokensV1(source)'
    assert k in o
    for x,y in (('moduleDeclarationsV1(source).filter','moduleDeclarationsV1(source,tokens).filter'),('export function moduleDeclarationsV1(source:string)','export function moduleDeclarationsV1(source:string,'+k+')'),(' const tokens=rustTokensV1(source),found',' const found')): assert t.count(x)==1,x;t=t.replace(x,y)
    if 'export function moduleMountsV1(source:string)' in t: t=t.replace('export function moduleMountsV1(source:string)','export function moduleMountsV1(source:string,'+k+')')
    assert t.count(k)==2,t[:900];return t
one('🏡️resident/🏛️service/🌐️host/🟨️.mjs',host);one('🚧️limits/🧭️module-paths/🟦️.ts',paths)
json.dump(d,open(S+'stage.json','w'),ensure_ascii=False,indent=2)
