#!/usr/bin/env python3
"""🧹️ Takes the two members of the packages deleted on 23 December 2026 out of the framework manifest again, from the present file, under the main session's conditions: only these two lines differ from the version live had before, both packages are absent, the replaced version is saved, the workspace loads afterwards, at most three times today. `members-out.py [--put]`"""
import glob,hashlib,json,os,subprocess,sys,time
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/replaced-on-live-2026-12-27/';p='🧰️framework/Cargo.toml';LOG=H+'framework-members.tsv'
B='🔨️modules/🧊️3d/';D=[B+'📐️brep/⚙️engine/🧪️tests/🥣️companion',B+'🥽️mesh/📄️document/🧪️tests/🥣️companion'];lines=[f'    "{d}/📦️packages/🦀️rust",\n' for d in D]
sha=lambda t:hashlib.sha256(t.encode()).hexdigest();now=open(R+p,encoding='utf8').read()
if not any(l in now for l in lines):sys.exit('nothing to do: neither member is listed')
if time.strftime('%Y-%m-%d')!='2026-12-27':sys.exit('the permission was for 27 December only')
for d in D:
 if glob.glob(glob.escape(R+'🧰️framework/'+d)+'/**/*.*',recursive=True):sys.exit('STOP: files of a deleted package are on live: '+d+'; this is a conflict, tell the main session')
done=open(LOG,encoding='utf8').read().count('\n') if os.path.exists(LOG) else 0
if done>=3:sys.exit('STOP: already three times today; tell the main session')
past=[]
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
 if time.time()-os.path.getmtime(f)>86400:continue
 for l in open(f,errors='replace'):
  if 'Cargo.toml' in l:
   try:e=json.loads(l)
   except ValueError:continue
   if e.get('path')==p and e.get('operation')=='put':past.append((e['hlc'],e.get('sha256')or'',e.get('base')or''))
arrived=[x for x in sorted(past) if x[1]==sha(now)]
if not arrived:sys.exit('STOP: the present file is in no journal; somebody changed it here')
b=arrived[-1][2];before=open(f'/Users/Shared/semio-store/v1/blobs/{b[:2]}/{b}',encoding='utf8').read()
new=now
for l in lines:new=new.replace(l,'')
clean=before
for l in lines:clean=clean.replace(l,'')
if new!=clean:sys.exit('STOP: the file differs from its base in more than the two members')
print('present',sha(now)[:8],'base',b[:8],'new',sha(new)[:8])
if '--put' in sys.argv:
 os.makedirs(H,exist_ok=True);open(H+sha(now)[:12]+'-framework-Cargo.toml','w',encoding='utf8').write(now);t=R+p+f'.{os.getpid()}.tmp';open(t,'w',encoding='utf8').write(new);os.chmod(t,os.stat(R+p).st_mode)
 if open(R+p,encoding='utf8').read()!=now:os.remove(t);sys.exit('live moved')
 os.replace(t,R+p);open(LOG,'a',encoding='utf8').write('\t'.join([time.strftime('%H:%M:%S'),sha(now),sha(new)])+'\n')
 g=subprocess.run(['python3','-I',R+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/cargo-gaps.py'],stdout=subprocess.PIPE,cwd=R).stdout.decode();print('PUT',sha(new)[:8],'time',done+1,'today |',g.split('\n')[0])
