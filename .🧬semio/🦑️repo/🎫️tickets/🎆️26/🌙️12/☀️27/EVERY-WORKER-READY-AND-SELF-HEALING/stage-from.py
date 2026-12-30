"""🧺️ Writes files of one worker into a stage; never touches live. New files get no base, existing ones live's checksum. Usage: stage-from.py <stage> <machine> <title> <path>…"""
import base64,hashlib,json,os,subprocess,sys
os.environ['SEMIO_REPO_SELF_REINSTALL']='off';s,m,title=sys.argv[1:4];P=[os.path.normpath(p) for p in sys.argv[4:]];S=os.path.expanduser('~/.local/share/semio/'+s)
assert not os.path.exists(S),'stage exists'
o=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'read','--json','--language=en','--input='+json.dumps({'paths':P},ensure_ascii=False)],capture_output=True,text=True,timeout=55).stdout;r=json.loads(o[o.index('{'):]);assert not r['result'].get('rest'),'the machine left files out, ask for fewer';A={x['path']:x for x in r['result']['rows'] if x.get('sha256')}
assert len(A)==len(P),'not all there: '+str(set(P)-set(A));bases={}
for p in P:
    b=base64.b64decode(A[p]['base64']);assert hashlib.sha256(b).hexdigest()==A[p]['sha256'];f=S+'/tree/'+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,'wb').write(b);bases[p]=hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.exists(p) else None;print(A[p]['sha256'][:8],len(b),p[-70:])
json.dump({'version':1,'id':s,'lane':'agent','title':title,'bases':bases,'deletes':[]},open(S+'/stage.json','w'),ensure_ascii=False,indent=1)
