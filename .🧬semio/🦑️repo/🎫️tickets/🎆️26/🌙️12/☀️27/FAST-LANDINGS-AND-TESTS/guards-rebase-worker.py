"""🔀️ Lays the two additions of the guards stage over live's present text of the remote-operation worker and sets its base to it. Usage: guards-rebase-worker.py <stage>. Exit 1 when a place is not found once."""
import difflib,hashlib,json,os,sys
S=os.path.expanduser('~/.local/share/semio/')+sys.argv[1]+'/';R='/Users/ueli/Documents/semio/';d=json.load(open(S+'stage.json'))
with_text=lambda f:open(f,encoding='utf8').read()
p=next(p for p in d['bases'] if p.endswith('🛰️remote-operation/👷️worker/🟦️.ts'));v=with_text(R+p);b=with_text(S+'base/'+d['bases'][p])
for x in difflib.unified_diff(b.split('\n'),v.split('\n'),n=0,lineterm=''):print('  live',x[:230])
f=v.split('\n')[0]+'\n';i='import {TEST_FILE_PLACE_VARIABLE_V1} from "../../../../🔬️test-file/🚫️banned/🟦️.ts";\n';a='SEMIO_TEST_FILE_OFFLOAD:"never",SEMIO_LANGUAGE:request.language,...carried'
if v.count(a)!=1 or i in v:sys.exit(print('place not found once',v.count(a)) or 1)
t=(f+i+v[len(f):]).replace(a,'SEMIO_TEST_FILE_OFFLOAD:"never",[TEST_FILE_PLACE_VARIABLE_V1]:"worker",SEMIO_LANGUAGE:request.language,...carried')
h=hashlib.sha256(v.encode()).hexdigest();open(S+'tree/'+p,'w',encoding='utf8').write(t);open(S+'base/'+h,'w',encoding='utf8').write(v);d['bases'][p]=h;json.dump(d,open(S+'stage.json','w'),ensure_ascii=False,indent=2);print('merged')
