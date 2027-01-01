#!/usr/bin/env python3
"""🕰️ A Mac that is behind sends changes on an old base: what happens to the newer texts of others? (1 January, 13:38:41: g1-m01's two lines on the base of 09:56 took eleven newer versions.)

TRIAL=stale-base-trial.py zsh base-trial.sh <new program> <new scratch folder> --expect=today --old=<fb1d489b> --lib=<store-questions.dylib> [--files=40]
A third Mac c only reads; it runs the program b does not run, so that today's and the new one stand side by side in every pair but the first and last, where c runs the other one too. "One truth" = all three hold the same text.
Four pairs: a (the one with the newer texts) and b (the one behind) each run today's program or the new one. b has had its first start before, so its changes are daily work, not the first-start list.
The rule in both programs (StaleWriterPolicy): a sending on an old base is refused when the newer text is at least 15 minutes older than the sending; younger it is taken whole.
OLD: as OFF, but the newer texts are 16 minutes old: refused; what becomes of b's change? OFF: b is off, a sends three newer versions of each file, b's author changes another place (half of the files) or the same place (other half), b starts. SLOW: b runs, its store answers 150 ms late and 300 other files arrive; then a sends a newer version and b's author changes the file at once."""
import os,sys,time,threading
T0=os.path.dirname(os.path.abspath(__file__));src=open(T0+'/program-trial.py',encoding='utf8').read();exec(src[:src.index('def spread_setup():')])
LIB=f'{S}/store-questions.dylib';shutil.copy(option('lib'),LIB);N=int(option('files','40'));out=[];lock=threading.Lock()
L=lambda d:''.join(d.get(i,f'line {i}\n') for i in range(60))
def judge(w,name,P,same,versions):
 R=dict(both=0,asOnly=0,bsOnly=0,neither=0);apart=0;at={}
 for side in 'abc':
  c=dict(R)
  for p in P:
   t=w.text(side,p) or '';x=all(f'a {k} of {p}\n' in t for k in versions);y=f'b of {p}\n' in t;c['both' if x and y else 'asOnly' if x else 'bsOnly' if y else 'neither']+=1
  at[side]=c
 e=[x.get('base') for p in P for x in w.sent('b',p)][:400];lost=f'{w.tree("b")}/.cache/f/lost';k=sum(len(f) for _,_,f in os.walk(lost))
 row=f"{name} | {'same place' if same else 'another place'} | {len(P)} files | at a {at['a']} | at b {at['b']} | at c {at['c']} | ONE TRUTH {sum(w.text('a',p)==w.text('b',p)==w.text('c',p) for p in P)} of {len(P)} | b sent {len(e)} | texts beside in b's lost {k} | b's finding {(w.finding('b','stale-base-write') or w.finding('b','unpublished-kept') or '-')[:110]}"
 with lock:out.append(row);print('RESULT '+row,flush=True)
def pair(x,y):
 w=World(f'{x}{y}','a','b');n=f'a {x}, b {y}'
 try:
  seal(w.store,'old');seal(w.store,'new');z='new' if y=='old' else 'old';scratch_tree(w.tree('c'));replica('old','join','--group','g1','--origin',w.origin('c'),'--store',w.store,'--worktree',w.tree('c'));w.start('c',z);n=f'a {x}, b {y}, c {z}'
  w.start('a',x);w.start('b',y);time.sleep(6);off=[f'off/f{i:03}.txt' for i in range(N)];slow=[f'slow/f{i:03}.txt' for i in range(N)];aged=[f'aged/f{i:03}.txt' for i in range(N)]
  for p in off+slow+aged:w.put('a',p,L({}))
  need(lambda:all(w.text(t,p)==L({}) for t in 'bc' for p in off+slow+aged),400,'the first texts at b');time.sleep(20)
  w.stop('b')
  for k in (1,2,3):
   for p in off:w.put('a',p,L({10+j:f'a {j} of {p}\n' for j in range(1,k+1)}))
   need(lambda:all(w.sent('a',p,L({10+j:f'a {j} of {p}\n' for j in range(1,k+1)})) for p in off),300,f'a sends version {k}');time.sleep(3)
  for i,p in enumerate(off):w.put('b',p,L({(50 if i%2 else 11):f'b of {p}\n'}))
  time.sleep(2);w.start('b',y);time.sleep(150)
  judge(w,f'{n} OFF',off[1::2],False,(1,2,3));judge(w,f'{n} OFF',off[0::2],True,(1,2,3))
  w.stop('b');w.start('b',y,DYLD_INSERT_LIBRARIES=LIB,TRIAL_STORE=w.store,TRIAL_COUNT=f'{w.root}/n',TRIAL_MS='150');time.sleep(20)
  for i in range(300):w.put('a',f'flood/f{i:03}.txt',f'flood {i}\n')
  time.sleep(4)
  for p in slow:w.put('a',p,L({11:f'a 1 of {p}\n'}))
  time.sleep(1)
  for i,p in enumerate(slow):w.put('b',p,L({(50 if i%2 else 11):f'b of {p}\n'}))
  until(lambda:all(w.text('b',f'flood/f{i:03}.txt') for i in range(300)),500);time.sleep(90)
  judge(w,f'{n} SLOW',slow[1::2],False,(1,));judge(w,f'{n} SLOW',slow[0::2],True,(1,))
  w.stop('b');w.start('b',y);time.sleep(20);w.stop('b');old={i:f'a 1 of {{p}}\n' for i in (11,)}
  for p in aged:w.put('a',p,L({11:f'a 1 of {p}\n'}))
  need(lambda:all(w.sent('a',p,L({11:f'a 1 of {p}\n'})) for p in aged),300,'a sends the aged ones');time.sleep(int(option('age','960')))
  for i,p in enumerate(aged):w.put('b',p,L({(50 if i%2 else 11):f'b of {p}\n'}))
  time.sleep(2);w.start('b',y);time.sleep(240)
  judge(w,f'{n} OLD',aged[1::2],False,(1,));judge(w,f'{n} OLD',aged[0::2],True,(1,))
 except Exception as error:
  with lock:out.append(f'{n} STOPPED {error}');print('RESULT '+out[-1],flush=True)
threads=[threading.Thread(target=pair,args=p) for p in (('old','old'),('old','new'),('new','old'),('new','new'))]
try:
 for t in threads:t.start()
 for t in threads:t.join()
finally:end_all();json.dump(out,open(f'{S}/result.json','w'),ensure_ascii=False,indent=1)
