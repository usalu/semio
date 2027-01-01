#!/usr/bin/env python3
"""❓️ How many questions does one round of the sync ask the store, and how long does it take, with 0, 1 and 100 new files that have not left? Today's program and the new one side by side, with a quick store and with one that waits before each answer.

TRIAL=questions-trial.py zsh base-trial.sh <new program> <new scratch folder> --expect=today --old=<fb1d489b> --lib=<store-questions.dylib> [--ms=200] [--mbps=20] [--quick=45] [--slow=240]
The store has as many journal files as the real one (the number a Mac, real on 1 January), each with one small file. git: the question over the whole history takes 30 s, the one with paths is quick (both measured on the hub). Both programs are sealed and installed. Each case: program off, files laid, program on, watch, program off and on, watch. In the new program files laid while it was off stand on the first-start list: the state of a Mac after the change."""
import os,sys,time,json,struct,threading,re,bisect
T0=os.path.dirname(os.path.abspath(__file__));src=open(T0+'/program-trial.py',encoding='utf8').read();exec(src[:src.index('def spread_setup():')])
SEGMENTS=[5,8,9,57,1,1,7,7,11,7,9,4,6,12,10,5,7,1,9,5,3,109];LIB=f'{S}/store-questions.dylib';shutil.copy(option('lib'),LIB)
MS,MBPS,QUICK,SLOWLY=(int(option(k,d)) for k,d in(('ms','200'),('mbps','20'),('quick','45'),('slow','240')))
GIT=f'{S}/git-whole-30s';open(GIT,'w').write('#!/bin/sh\ncase " $* " in *..*) ;; *" --name-only "*" -- "*) ;; *" --name-only "*) sleep 30 ;; esac\nexec /usr/bin/git "$@"\n');os.chmod(GIT,0o755)
CASES,TIMES=tuple(map(int,option('cases','0,1,100').split(','))),int(option('times','2'));KINDS=('open','stat','list','change','reads','bytes');out=[];lock=threading.Lock()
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
def program(label,listed=False):
 name0=label+('-with-list' if listed else '');w=World(f'ask{name0}','x','y');key=f'ask{name0}-y';tree=w.tree('y');E=f'{w.root}/entry/native';os.makedirs(E);shutil.copy(PROGRAM[label],f'{E}/repo');os.chmod(f'{E}/repo',0o755)
 D=digest_of(PROGRAM[label]);open(f'{E}/repo.digest','w').write(D);seal(w.store,label,D);N=f'{w.root}/numbers';O=f'{w.store}/v1/origins/{w.origin("y")}/'
 names=flood(w);log=f'{w.root}/y.log'
 def numbers():
  try:return struct.unpack('<24Q',open(N,'rb').read(192))
  except (OSError,struct.error):return (0,)*24
 def go(ms,mbps):
  start(key,f'{E}/repo',tree,w.store,log,home=f'{w.root}/home-y',SEMIO_FLEET_ENTRY_DIR=f'{w.root}/entry',SEMIO_GIT=GIT,DYLD_INSERT_LIBRARIES=LIB,TRIAL_STORE=w.store,TRIAL_COUNT=N,TRIAL_MS=str(ms),TRIAL_MBPS=str(mbps))
 def watch(name,seconds):
  at,values,t0,size=[],[],time.time(),os.path.getsize(log)
  while time.time()-t0<seconds and daemons[key].poll() is None:at.append(time.time()*1000);values.append(numbers());time.sleep(0.05)
  rounds=[]
  for l in open(log,errors='replace').read()[size:].split('\n'):
   try:e=json.loads(l)
   except ValueError:continue
   if e.get('event')!='slow-turn' or 'endMs' not in e:continue
   a,b=bisect.bisect_left(at,e['endMs']-e['milliseconds']),min(bisect.bisect_left(at,e['endMs']),len(at)-1)
   if a>=b and a:a-=1
   stages={k:int(v) for k,v in re.findall(r'(\w+)=(\d+)',e['en'])};d=[y-x for x,y in zip(values[min(a,len(at)-1)],values[b])];rounds.append((e['milliseconds'],sum(stages.get(k,0) for k in ('publish','hot','walk')),stages,sum(d[c*6+k] for c in range(3) for k in range(4)),d))
  total=[y-x for x,y in zip(values[0],values[-1])];ask=lambda d:{c:{k:d[i*6+j] for j,k in enumerate(KINDS) if d[i*6+j]} for i,c in enumerate(('journals','contents','other'))}
  sent=sum(bool(w.sent('y',f'wait-{i:03}.txt')) for i in range(100));worst=max(rounds,key=lambda r:r[0],default=(0,0,{},0,[0]*24));middle=sorted(x[0] for x in rounds)[len(rounds)//2] if rounds else 0
  row=f'{name0} | {name} | questions a minute {round(sum(total[c*6+k] for c in range(3) for k in range(4))*60/seconds)} | MB read a minute {total[5]+total[11]+total[17]>>20} in {seconds} s | rounds over half a second {len(rounds)}, middle {middle} ms | longest: {worst[0]} ms, of it sending {worst[1]}, steps {worst[2]}, questions in it {worst[3]} {json.dumps(ask(worst[4]))} | of the files sent {sent} | ground {json.load(open(O+"attest.json")).get("publishGround")} | listed {len(w.body("y")["rows"])} | runs {daemons[key].poll() is None}'
  tail=at[-1]-max([json.loads(l)['endMs'] for l in open(log,errors='replace').read()[size:].split('\n') if '"slow-turn"' in l and l.endswith('}')],default=at[0]);row+=f' | no round ended for the last {tail/1000:.0f} s'
  with lock:out.append(row);print('RESULT '+row,flush=True)
 try:
  if listed:
   for i in range(100):open(f'{tree}/wait-{i:03}.txt','w').write(f'waiting {i}\n')
  go(0,0);need(lambda:all(os.path.exists(f'{tree}/{p}') for p in names),600,f'the {len(names)} files of the others arrive at {label}');time.sleep(30)
  for count in ((100,) if listed else CASES):
   stop(key)
   for i in range(count):
    if not os.path.exists(f'{tree}/wait-{i:03}.txt'):open(f'{tree}/wait-{i:03}.txt','w').write(f'waiting {i}\n')
   go(0,0);time.sleep(25)
   for n in range(1,TIMES+1) if QUICK else ():
    stop(key);go(0,0);time.sleep(8);watch(f'{count} files, quick store, {n}',QUICK)
   for n in range(1,TIMES+1):
    stop(key);go(MS,MBPS);time.sleep(8);watch(f'{count} files, {MS} ms an answer, {n}',SLOWLY)
 except Exception as error:
  with lock:out.append(f'{name0} STOPPED {type(error).__name__}: {error}');print('RESULT '+out[-1],flush=True)
threads=[threading.Thread(target=program,args=a) for a in (('old',),('new',),('new',True))[:2 if '--no-list' in sys.argv else 3]]
try:
 for t in threads:t.start()
 for t in threads:t.join()
finally:
 end_all();json.dump(out,open(f'{S}/result.json','w'),ensure_ascii=False,indent=1)
