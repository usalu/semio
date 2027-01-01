#!/usr/bin/env python3
"""🫥️ The first Mac when the sealed copy of its program vanishes under it: while it runs, and with a restart right after. Harmless means: no own text replaced, no old work sent, no restart by itself.

TRIAL=vanish-trial.py zsh base-trial.sh <new program> <new scratch folder> --expect=today --old=<fb1d489b>
a runs today's program, b the new one, its copy under its own sum as planned, installed below a scratch entry folder: only an installed program lays, publishes and pins its own copy. The copy is taken away with the real tool (`copy-in-the-store.py away <sum> --alarm`)."""
import os,sys,time,json,subprocess
T0=os.path.dirname(os.path.abspath(__file__));src=open(T0+'/program-trial.py',encoding='utf8').read();exec(src[:src.index('def spread_setup():')])
NEWSUM=digest_of(PROGRAM['new']);w=World('vanish','a','b');COPY=f'{w.store}/v1/bootstrap/code/{NEWSUM}';O=f'{w.store}/v1/origins/{w.origin("b")}/'
def js(name):
 try:return json.load(open(O+name))
 except (OSError,ValueError):return {}
PIN=f'{w.store}/v1/bootstrap/event-pins.json';EARLIER=json.dumps({'version':1,'pins':{'1':'0'*64}})
pin=lambda:'names the new program' if NEWSUM in (read(PIN) or '') else 'as before' if read(PIN)==EARLIER else 'another: '+(read(PIN) or 'gone')[:60]
ground=lambda:js('attest.json').get('publishGround')
begun=lambda:js('activity.json').get('startedMs')
def away():
 r=subprocess.run([sys.executable,'-I',T0+'/copy-in-the-store.py','away',NEWSUM,'--alarm',f'--store={w.store}'],capture_output=True,text=True);print('  away:',(r.stdout+r.stderr).strip(),flush=True);return not os.path.exists(COPY)
def watch(seconds):
 t0=time.time();seen=[];last=None
 while time.time()-t0<seconds:
  now=(ground(),os.path.isdir(COPY),daemons['vanish-b'].poll() is None,pin())
  if now!=last:seen.append((int(time.time()-t0),)+now);print('  after',seen[-1][0],'s: ground, copy there, running, pin =',now,flush=True);last=now
  time.sleep(2)
 return seen
E=f'{w.root}/entry-b';BIN=f'{E}/native/repo';os.makedirs(f'{E}/native');shutil.copy(PROGRAM['new'],BIN);os.chmod(BIN,0o755);open(f'{E}/native/repo.digest','w').write(NEWSUM)
def go_new():
 before=begun();start('vanish-b',BIN,w.tree('b'),w.store,f'{w.root}/b.log',home=f'{w.root}/home-b',SEMIO_FLEET_ENTRY_DIR=E);need(lambda:begun() not in (None,before),120,'b has begun')
old=lambda:[p for p,t in(('known.txt','mine, unsent\n'),('old-new.txt','old and unsent\n')) if w.sent('b',p,t)]
own=lambda:(w.text('b','known.txt'),w.text('b','old-new.txt'))
KEEP=('mine, unsent\n','old and unsent\n')
def daily(name,limit):
 w.put('b',name,name+'\n');return bool(until(lambda:w.text('a',name)==name+'\n',limit))
try:
 seal(w.store,'old');w.start('a','old');w.start('b','old');time.sleep(5);w.put('a','known.txt','one\n');need(lambda:w.text('b','known.txt')=='one\n',300,'known.txt reaches b');time.sleep(10);w.stop('b')
 w.put('b','known.txt',KEEP[0]);w.put('b','old-new.txt',KEEP[1]);time.sleep(3)
 seal(w.store,'new',NEWSUM);open(PIN,'w').write(EARLIER);go_new();need(lambda:ground()=='ok',180,'b is sealed');first=begun()
 row('1','sealed from the start, sends daily work, old work stays',f'daily arrives: {daily("day-1.txt",240)}, old work sent: {old()}',bool(w.text('a','day-1.txt')) and not old())
 before=watch(660);row('0','copy lies there beforehand: the Mac does not pin it in eleven minutes',f'{before}',pin()!='names the new program')
 gone=away();seen=watch(1000)
 row('2','copy vanishes while it runs: same start, no old work sent, own texts whole',f'gone {gone}; seen {seen}; old sent {old()}; own {own()==KEEP}',gone and begun()==first and not old() and own()==KEEP and all(s[3] for s in seen))
 row('3','daily work after that',f'arrives: {daily("day-2.txt",240)}; copy there again: {os.path.isdir(COPY)}',bool(w.text('a','day-2.txt')))
 w.stop('b')
 if os.path.isdir(COPY):away()
 go_new();time.sleep(60);w.put('b','seed.txt','changed while unsealed\n');w.put('b','day-3.txt','day-3.txt\n');time.sleep(20);w.put('a','seed.txt','from a\n');time.sleep(60)
 g=ground();row('4','restart with the copy gone: what the guard reads after two minutes',f'ground {g}; start stays {begun()!=first}; own changed text: {w.text("b","seed.txt")!r}; old sent {old()}',w.text('b','seed.txt') is not None and 'changed while unsealed' in w.text('b','seed.txt') and not old() and own()==KEEP)
 w.stop('b');time.sleep(20)
 row('5','sync off, as the guard would do: nothing lost',f'{w.text("b","seed.txt")!r}, {w.text("b","day-3.txt")!r}, own {own()==KEEP}','changed while unsealed' in (w.text('b','seed.txt') or '') and w.text('b','day-3.txt')=='day-3.txt\n' and own()==KEEP)
 go_new();seen=watch(1000)
 row('6','on again without a copy: when does it lay its own and send again',f'seen {seen}; old sent {old()}; own {own()==KEEP}; day-3 arrived {w.text("a","day-3.txt")!r}; seed on b {w.text("b","seed.txt")!r}',not old() and own()==KEEP and 'changed while unsealed' in (w.text('b','seed.txt') or ''))
except Exception as error:row('-','the trial stopped',f'{type(error).__name__}: {error}',False)
finally:end_all()
bad=[r for r in rows if r[3]!='passed'];print(f'{len(rows)-len(bad)} of {len(rows)} rows passed');sys.exit(1 if bad or len(rows)!=7 else 0)
