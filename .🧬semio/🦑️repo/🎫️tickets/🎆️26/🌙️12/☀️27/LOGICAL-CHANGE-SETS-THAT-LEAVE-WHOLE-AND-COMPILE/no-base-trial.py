#!/usr/bin/env python3
"""🕳️ A file that no journal knows lies unsent on a sending machine, and another version of it arrives (the ten renderer files of 1 January 2027): what becomes of the own text, with today's program and with the second one?

TRIAL=no-base-trial.py zsh base-trial.sh <new program> <new scratch folder> --expect=today --old=<fb1d489b program> --mine=<text> --theirs=<text>
Git on that machine never answers, as on a loaded Mac, so the own file waits. Each case without and with a copy of the own text in the store. For the new program also a file that lay there before its first start (`listed`)."""
import os,sys,time,json
T0=os.path.dirname(os.path.abspath(__file__));src=open(T0+'/program-trial.py',encoding='utf8').read();exec(src[:src.index('def framework(world,t,ours):')].replace("SLOW,NEVER=stand_in('git-40s',40),stand_in('git-never',3600)","NEVER=stand_in('git-never',3600)"))
raw=lambda p:open(p,encoding='utf8',newline='').read();MINE,THEIRS=raw(option('mine')),raw(option('theirs'));OUT=[]
blob=lambda w,t:f'{w.store}/v1/blobs/{sha(t)[:2]}/{sha(t)}'
def lost(w):
 out=[]
 for d,_,F in os.walk(f"{w.tree('b')}/.cache/f/lost"):
  for f in F:
   if not f.startswith('.') and f!='stale-writes.jsonl':out.append(read(f'{d}/{f}'))
 return out
def one(label):
 w=World(f'nobase-{label}','a','b');seal(w.store,'old');seal(w.store,'new');w.start('a','old')
 kinds=['running','running-copy']+(['listed','listed-copy'] if label=='new' else []);own={k:MINE+f'// {k}\n' for k in kinds};their={k:THEIRS+f'// {k}\n' for k in kinds};P={k:f'x/{k}/🟦️.ts' for k in kinds}
 for k in kinds:
  if k.startswith('listed'):w.put('b',P[k],own[k])
 time.sleep(3);w.start('b',label,SEMIO_GIT=NEVER);time.sleep(45)
 for k in kinds:
  if not k.startswith('listed'):w.put('b',P[k],own[k])
 time.sleep(60)
 for k in kinds:
  by_itself=os.path.exists(blob(w,own[k]))
  if k.endswith('copy') and not by_itself:os.makedirs(os.path.dirname(blob(w,own[k])),exist_ok=True);open(blob(w,own[k]),'w',encoding='utf8',newline='').write(own[k])
  print(f"  {label} {k}: sent before the other version came: {bool(w.sent('b',P[k]))}; the program had laid a copy by itself: {by_itself}",flush=True)
 for k in kinds:w.put('a',P[k],their[k])
 need(lambda:all(w.sent('a',P[k],their[k]) for k in kinds),300,'a has sent its versions');until(lambda:all(w.text('b',P[k])!=own[k] for k in kinds),100);time.sleep(60)
 L=lost(w)
 try:F=[f for f in json.load(open(f"{w.tree('b')}/.cache/f/health.json")).get('findings') or []]
 except (OSError,ValueError):F=[]
 try:C=json.load(open(f"{w.store}/v1/origins/{w.origin('b')}/conflicts.json"))['conflicts']
 except (OSError,ValueError):C=[]
 for k in kinds:
  now=w.text('b',P[k]);at='the own text stays' if now==own[k] else 'REPLACED by the other' if now==their[k] else f'another text ({sha(now or "")[:8]})'
  kept=own[k] in L;led=[c.get('reason') for c in C if c['path']==P[k] and c['loserSha256']==sha(own[k])];led2=[c.get('reason') for c in C if c['path']==P[k] and c['loserSha256']==sha(their[k])];back=[e.get('sha256','')[:8] for e in w.sent('b',P[k])]
  OUT.append(f"RESULT {label} | {k} | file on b: {at} | own text in .cache/f/lost: {kept} | other text in lost: {their[k] in L} | in the published record of conflicts as lost: {led or 'no'}, other: {led2 or 'no'} | named on the first-start list: {P[k] in w.listed('b')} | sent by b afterwards: {'its own text' if sha(own[k])[:8] in back else back or 'nothing'} | a holds then: {'its own' if w.text('a',P[k])==their[k] else 'b text' if w.text('a',P[k])==own[k] else 'another'}");print(OUT[-1],flush=True)
 print('  what the machine says:',[(f.get('kind'),(f.get('en') or '')[:170]) for f in F][:6],flush=True);w.stop('b');w.stop('a')
try:
 for label in ('old','new'):one(label)
except RuntimeError as error:print('THE TRIAL STOPPED:',error)
finally:end_all()
