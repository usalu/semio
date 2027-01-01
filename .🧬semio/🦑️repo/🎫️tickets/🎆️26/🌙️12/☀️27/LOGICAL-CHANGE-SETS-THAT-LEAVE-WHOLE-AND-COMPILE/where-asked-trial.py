#!/usr/bin/env python3
"""🗺️ Which questions the sync asks the store at rest and with one waiting file, by kind, file and place in the program: today's program and the new one.

TRIAL=where-asked-trial.py zsh base-trial.sh <new program> <new scratch folder> --expect=today --old=<fb1d489b> --lib=<store-questions.dylib> [--seconds=90]
The same store as questions-trial.py. git never answers the history question here, in either form, so that the one file waits in both. Table: where-asked.py <scratch folder>."""
import os,sys,time,json,struct,threading,re,bisect
T0=os.path.dirname(os.path.abspath(__file__));src=open(T0+'/program-trial.py',encoding='utf8').read();exec(src[:src.index('def spread_setup():')])
SEGMENTS=[5,8,9,57,1,1,7,7,11,7,9,4,6,12,10,5,7,1,9,5,3,109];LIB=f'{S}/store-questions.dylib';shutil.copy(option('lib'),LIB)
MS,MBPS,QUICK,SLOWLY=(int(option(k,d)) for k,d in(('ms','200'),('mbps','20'),('quick','45'),('slow','240')))
GIT=f'{S}/git-whole-30s';open(GIT,'w').write('#!/bin/sh\ncase " $* " in *..*) ;; *" --name-only "*" -- "*) ;; *" --name-only "*) sleep 30 ;; esac\nexec /usr/bin/git "$@"\n');os.chmod(GIT,0o755)
KINDS=('open','stat','list','change','reads','bytes');out=[];lock=threading.Lock()
def hlc(ms,o):return f'{ms}-000000-{o}'
def flood(w):
 body='flood\n';digest=sha(body);os.makedirs(f'{w.store}/v1/blobs/{digest[:2]}',exist_ok=True);open(f'{w.store}/v1/blobs/{digest[:2]}/{digest}','w').write(body)
 home=read(f'{w.store}/v1/origins/{w.origin("x")}/home.json');now=int(time.time()*1000)-3_600_000;names=[]
 for i,count in enumerate(SEGMENTS):
  o=f'scratch-o{i:02}';d=f'{w.store}/v1/origins/{o}';os.makedirs(f'{d}/segments');open(f'{d}/home.json','w').write(home)
  for k in range(count):
   p=f'flood/{o}/{k:03}.txt';names.append(p);line=json.dumps({"version":1,"hlc":hlc(now+k*1000+i,o),"operation":"put","path":p,"sha256":digest,"bytes":len(body),"executable":False,"kind":"file","base":None},separators=(',',':'))+'\n';open(f'{d}/segments/{k:012}.jsonl','w').write(line)
  open(f'{d}/head.json','w').write(json.dumps({"version":1,"segment":count-1,"bytes":len(line),"events":1,"hlc":hlc(now+(count-1)*1000+i,o)}))
 return names
NEVER_GIT=f'{S}/git-never-answers';open(NEVER_GIT,'w').write('#!/bin/sh\ncase " $* " in *..*) ;; *" --name-only "*) sleep 3600 ;; esac\nexec /usr/bin/git "$@"\n');os.chmod(NEVER_GIT,0o755);SECONDS=int(option('seconds','90'))
def program(label):
 name0=label;w=World(f'ask{name0}','x','y');key=f'ask{name0}-y';tree=w.tree('y');E=f'{w.root}/entry/native';os.makedirs(E);shutil.copy(PROGRAM[label],f'{E}/repo');os.chmod(f'{E}/repo',0o755)
 D=digest_of(PROGRAM[label]);open(f'{E}/repo.digest','w').write(D);seal(w.store,label,D);N=f'{w.root}/numbers';O=f'{w.store}/v1/origins/{w.origin("y")}/'
 names=flood(w);log=f'{w.root}/y.log'
 def numbers():
  try:return struct.unpack('<24Q',open(N,'rb').read(192))
  except (OSError,struct.error):return (0,)*24
 def go(ms,mbps):
  start(key,f'{E}/repo',tree,w.store,log,home=f'{w.root}/home-y',SEMIO_FLEET_ENTRY_DIR=f'{w.root}/entry',SEMIO_GIT=NEVER_GIT,TRIAL_LOG=f'{w.root}/asked.tsv',DYLD_INSERT_LIBRARIES=LIB,TRIAL_STORE=w.store,TRIAL_COUNT=N,TRIAL_MS=str(ms),TRIAL_MBPS=str(mbps))
 try:
  go(0,0);need(lambda:all(os.path.exists(f'{tree}/{p}') for p in names),600,f'the {len(names)} files of the others arrive at {label}');time.sleep(60)
  for case in ('at rest','one waiting file'):
   if case!='at rest':open(f'{tree}/wait-000.txt','w').write('waiting\n');time.sleep(20);stop(key);go(0,0);time.sleep(60)
   os.truncate(f'{w.root}/asked.tsv',0);turns=len(re.findall('slow-turn',read(log) or ''));time.sleep(SECONDS);shutil.copyfile(f'{w.root}/asked.tsv',f'{S}/{label} {case}.tsv')
   print('RESULT',label,case,'questions a minute',round(sum(1 for _ in open(f'{S}/{label} {case}.tsv',errors='replace'))*60/SECONDS),'| sent',bool(w.sent('y','wait-000.txt')),'| slow rounds',len(re.findall('slow-turn',read(log) or ''))-turns,flush=True)
 except Exception as error:print('RESULT',label,'STOPPED',type(error).__name__,error,flush=True)
threads=[threading.Thread(target=program,args=(l,)) for l in ('old','new')]
try:
 for t in threads:t.start()
 for t in threads:t.join()
finally:end_all()
