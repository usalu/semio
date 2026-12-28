"""rivalcheck.py <importer> <specifier>: checks the main session's conditions for a new file with rivals (27 December, 15:25)."""
__import__('os').environ['SEMIO_REPO_SELF_REINSTALL']='off'
import json,subprocess,os,sys,hashlib,base64,time,glob
from concurrent.futures import ThreadPoolExecutor
os.chdir('/Users/ueli/Documents/semio');H=os.path.expanduser('~/.local/share/semio/');R=H+'repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo';T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/'
imp,spec=sys.argv[1:3];t=os.path.normpath(os.path.join(os.path.dirname(imp),spec));live=hashlib.sha256(open(imp,'rb').read()).hexdigest();who=None
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    if os.path.getmtime(f)<time.time()-86400:continue
    for l in open(f,encoding='utf8',errors='replace'):
        if live in l:
            e=json.loads(l)
            if e['path']==imp and (who is None or e['hlc']<who[0]):who=(e['hlc'],f.split('/')[-3])
M=['g1-m%02d'%i for i in(1,2,3,6,7,8,10,11,14,15,16,17,18,20,21,22)]
def ask(m):
    for _ in(1,2):
        try:
            o=subprocess.run([R,'fleet','mesh','call',m,'read','--json','--language=en','--input='+json.dumps({'paths':[t,imp]},ensure_ascii=False)],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,timeout=120).stdout.decode();return m,{x['path']:x for x in json.loads(o[o.index('{'):])['result']['rows']}
        except Exception:pass
    return m,None
with ThreadPoolExecutor(4) as x:A=dict(x.map(ask,M))
C=lambda ms:time.strftime('%d %H:%M:%S',time.localtime(ms/1000));none=[m for m in M if A[m] is None];sender=who and who[1];print('importer',imp[-60:],live[:8],'sent by',who and (sender,C(int(who[0][:13]))),'| no answer',none)
own=(A.get(sender) or {}).get(t) or {};ok={'every machine answered':not none,'sender has the file':bool(own.get('sha256'))};old=True;after=True
for m in M:
    r=(A[m] or {}).get(t) or {};i=(A[m] or {}).get(imp) or {}
    if not r.get('sha256'):continue
    D=H+'restore-reads-2026-12-27/'+m+'/';os.makedirs(D,exist_ok=True);open(D+hashlib.sha256(t.encode()).hexdigest()[:10]+'-'+r['sha256'][:8],'wb').write(base64.b64decode(r['base64']))
    print('  ',m,r['sha256'][:8],'written',C(r['mtimeMs']),'| importer there',(i.get('sha256')or'-')[:8],'since',C(i['mtimeMs']) if i.get('mtimeMs') else '-')
    if own.get('sha256') and r['sha256']!=own['sha256']:old&=own['mtimeMs']<r['mtimeMs'];after&=i.get('sha256')==live and i['mtimeMs']<r['mtimeMs']
ok['sender older than every rival']=old;ok['rivals written after this importer arrived']=after;ok['never deleted before']=subprocess.run(['python3','-I',T+'deleted-before.py',t],stdout=subprocess.DEVNULL).returncode==0
for k,v in ok.items():print('  ','yes' if v else 'NO ',k)
if all(ok.values()):
    S=H+'rival-'+hashlib.sha256(t.encode()).hexdigest()[:8]+'-stage/';os.makedirs(os.path.dirname(S+'tree/'+t),exist_ok=True);open(S+'tree/'+t,'wb').write(base64.b64decode(own['base64']));json.dump({"version":1,"id":os.path.basename(S[:-1]),"lane":"agent","title":"Missing new file of "+sender+"; rivals are later stand-ins","bases":{t:None},"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=1);print('STAGE',os.path.basename(S[:-1]))
sys.exit(0 if all(ok.values()) else 5)
