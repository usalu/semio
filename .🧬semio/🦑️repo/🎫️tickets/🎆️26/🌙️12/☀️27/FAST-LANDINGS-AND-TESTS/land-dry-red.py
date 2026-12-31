"""🔴️ Builds `land-dry-red-CHECK-ONLY-stage`: only the tests and vectors of `land-dry-stage` on live's sources. Usage (under no-write-to-live.sh): python3 -I land-dry-red.py"""
import json,os,shutil
H=os.path.expanduser('~/.local/share/semio/');A,B=H+'land-dry-stage/',H+'land-dry-red-CHECK-ONLY-stage/'
shutil.rmtree(B,ignore_errors=True);j=json.load(open(A+'stage.json',encoding='utf8'));j['id']='land-dry-red-CHECK-ONLY';j['bases']={p:h for p,h in j['bases'].items() if '/🧪️tests/' in p}
for p,h in j['bases'].items():
    os.makedirs(os.path.dirname(B+'tree/'+p),exist_ok=True);shutil.copyfile(A+'tree/'+p,B+'tree/'+p);os.makedirs(B+'base',exist_ok=True)
    if h:shutil.copyfile(A+'base/'+h,B+'base/'+h)
json.dump(j,open(B+'stage.json','w'),ensure_ascii=False,indent=2);print(len(j['bases']),'files')
