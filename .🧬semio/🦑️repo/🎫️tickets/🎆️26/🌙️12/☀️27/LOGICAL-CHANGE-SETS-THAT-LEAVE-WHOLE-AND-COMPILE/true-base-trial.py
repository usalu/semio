#!/usr/bin/env python3
"""🧱️ Does a program name the base a file was really built on? The two losses of 31 December, with today's program and the new one on Mac b; Mac a runs today's.

TRIAL=true-base-trial.py zsh base-trial.sh <new program> <new scratch folder> --expect=today --old=<fb1d489b>
A: b has laid a's newer text, then somebody on b writes the OLDER text plus 19 lines over it (17:17:09). B: b has never had the file, a's text is on the way, b has its own (04:16:25); once while b is off, once while it runs."""
import os,sys,time
T0=os.path.dirname(os.path.abspath(__file__));src=open(T0+'/program-trial.py',encoding='utf8').read();exec(src[:src.index('def spread_setup():')])
one=[f'line {i} of the first text\n' for i in range(150)];two=one[:40]+[f'new line {i} of a\n' for i in range(79)]+one[40:];stale=one[:100]+[f'line {i} that b adds\n' for i in range(19)]+one[100:]
T=lambda lines:''.join(lines);NEW=[f'new line {i} of a\n' for i in range(79)];ADD=[f'line {i} that b adds\n' for i in range(19)]
def has(text,lines):return sum(l in (text or '') for l in lines)
def names(w,t,p):
 e=w.sent(t,p);known={sha(T(one)):'the older text',sha(T(two)):"a's newer text",None:'NO BASE'}
 return [known.get(x.get('base'),str(x.get('base'))[:8]) for x in e]
def run(label):
 w=World(f'base{label}','a','b');seal(w.store,'old')
 if label=='new':seal(w.store,'new')
 w.start('a','old');w.start('b',label);time.sleep(5)
 w.put('a','known.ts',T(one));need(lambda:w.text('b','known.ts')==T(one),300,'first text at b');time.sleep(5)
 w.put('a','known.ts',T(two));need(lambda:w.text('b','known.ts')==T(two),300,'newer text at b');time.sleep(8)
 w.put('b','known.ts',T(stale));time.sleep(90);a,b=w.text('a','known.ts'),w.text('b','known.ts')
 row(f'A {label}','older text plus 19 lines written over the newer one',f"b sent {len(w.sent('b','known.ts'))}, naming {names(w,'b','known.ts')}; at a: {has(a,NEW)} of a's 79 lines, {has(a,ADD)} of b's 19; at b: {has(b,NEW)} and {has(b,ADD)}; finding {(w.finding('b','stale-base-write') or '-')[:160]}",has(a,NEW)==79 and has(a,ADD)==19 or not w.sent('b','known.ts'))
 def lost(p):
  d=f'{w.tree("b")}/.cache/f/lost';return [x for r,_,fs in os.walk(d) for f in fs for x in [open(f'{r}/{f}',errors='replace').read()] if p.split('/')[-1] in f or 'of the first text' in x or 'mine' in x]
 def case(number,what,path,off):
  mine=''.join(f'{path}: line {i} of mine\n' for i in range(150));theirs=''.join(f'{path}: line {i} of a\n' for i in range(120))
  if off:w.stop('b');w.put('a',path,theirs);need(lambda:w.sent('a',path),240,f'a sends {path}');time.sleep(3);w.put('b',path,mine);time.sleep(2);w.start('b',label)
  else:w.put('a',path,theirs);w.put('b',path,mine)
  time.sleep(100);a,b=w.text('a',path),w.text('b',path);L=lost(path);say=lambda t:'own' if t==mine else "a's" if t==theirs else 'both' if t and 'of mine' in t and 'of a' in t else 'gone' if t is None else 'else'
  row(number,what,f"b sent {names(w,'b',path)}; at a: {say(a)}; at b: {say(b)}; beside in lost: own {mine in L}, a's {theirs in L}; listed {path in w.listed('b')}; status {(w.finding('b','unpublished-kept') or w.finding('b','stale-base-write') or '-')[:200]}",b in (mine,) and a==theirs or say(b)=='both')
 case(f'B1 {label}',"own NEW text without a base, a's came while b was off",'off.ts',True)
 case(f'B2 {label}','both write the same new file at the same moment','both.ts',False)
 case(f'B3 {label}','the same as B1 once more','off-again.ts',True)
 w.stop('a');w.stop('b')
import threading
threads=[threading.Thread(target=guarded,args=(l,lambda l=l:run(l))) for l in ('old','new')]
try:
 for t in threads:t.start()
 for t in threads:t.join()
finally:end_all()
sys.exit(0)
