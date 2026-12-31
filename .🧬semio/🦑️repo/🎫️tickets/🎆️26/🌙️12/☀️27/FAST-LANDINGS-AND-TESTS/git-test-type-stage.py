"""🔕️ Builds `git-monitor-test-type-stage`: one conversion in the test of the quiet git environment, TS2352. Usage (under no-write-to-live.sh): python3 -I git-test-type-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';N='git-monitor-test-type-stage';S=os.path.expanduser('~/.local/share/semio/')+N+'/';P='🧰️framework/🔨️modules/🏃️process/🧰️tools/🌿️git/🔕️monitor/🧪️tests/🟦️.ts'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');b=open(R+P,'rb').read();h=hashlib.sha256(b).hexdigest();open(S+'base/'+h,'wb').write(b);t=b.decode();a='row.given as Record<string,string>';assert t.count(a)==1
os.makedirs(os.path.dirname(S+'tree/'+P));open(S+'tree/'+P,'w',encoding='utf8').write(t.replace(a,'row.given as unknown as Record<string,string>'))
json.dump({"version":1,"id":N,"lane":"agent","title":"The rows of the quiet git environment are read as what they are","after":[],"bases":{P:h},"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print('1 file')
