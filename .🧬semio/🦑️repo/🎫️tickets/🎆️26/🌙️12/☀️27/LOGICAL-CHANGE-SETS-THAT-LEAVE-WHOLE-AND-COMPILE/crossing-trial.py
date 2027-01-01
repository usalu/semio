#!/usr/bin/env python3
"""✖️ After two sendings have crossed: does the 15 minute rule still protect? (nest `🧭️dispatch`, 1 January: g1-m01 13:10:53, g1-m21 13:11:40 on the same base, g1-m01 again 14:44:16 on its own text; the 93 minute old text of g1-m21 went.)

TRIAL=crossing-trial.py zsh base-trial.sh <new program> <new scratch folder> --expect=today --old=<fb1d489b> [--age=960]
b sends first without seeing anybody, a sends 20 s later on the same older text. LATE: b's entry reaches the others after a's although its time is earlier (a slow Mac); SOON: before it. Then, 16 minutes later, b sends again on its own text, still without having read a's. Who reads: a and the hub, today's program and a new one (c)."""
import os,sys,time,threading
T0=os.path.dirname(os.path.abspath(__file__));src=open(T0+'/program-trial.py',encoding='utf8').read();exec(src[:src.index('def spread_setup():')])
L=lambda d:''.join(d.get(i,f'line {i}\n') for i in range(60));A={10:'a\n'};B={50:'b one\n'};B2={50:'b one\n',55:'b two\n'};lock=threading.Lock()
has=lambda t:''.join(('a ' if '\na\n' in (t or '') else '- ',"b1 " if 'b one' in (t or '') else '- ','b2' if 'b two' in (t or '') else '-'))
def run(late):
 w=World('late' if late else 'soon','a','b');o=w.origin('b');n='LATE' if late else 'SOON';scratch_tree(w.tree('c'));replica('old','join','--group','g1','--origin',w.origin('c'),'--store',w.store,'--worktree',w.tree('c'));LINK=f'{w.root}/store-of-b';os.symlink(w.store,LINK);P='x.ts';OTHER=f'{w.root}/store-before'
 go=lambda:start(f'{w.name}-b',PROGRAM['old'],w.tree('b'),LINK,f'{w.root}/b.log')
 def give():
  for d,_,fs in os.walk(f'{OTHER}/v1/blobs'):
   for f in fs:
    t=f'{w.store}/v1/blobs/'+os.path.relpath(f'{d}/{f}',f'{OTHER}/v1/blobs')
    if not os.path.exists(t):os.makedirs(os.path.dirname(t),exist_ok=True);shutil.copy2(f'{d}/{f}',t)
  shutil.copytree(f'{OTHER}/v1/origins/{o}',f'{w.store}/v1/origins/{o}',dirs_exist_ok=True)
  for h in os.listdir(f'{w.store}/v1/heads'):
   if h.startswith(o+'_'):os.unlink(f'{w.store}/v1/heads/{h}')
  for h in os.listdir(f'{OTHER}/v1/heads'):
   if h.startswith(o+'_'):shutil.copy2(f'{OTHER}/v1/heads/{h}',f'{w.store}/v1/heads/{h}')
 def b_sends(t):
  w.put('b',P,t);real=w.store;w.store=OTHER;need(lambda:w.sent('b',P,t),240,'b sends');w.store=real
 show=lambda when:print('RESULT',n,when,'| a',has(w.text('a',P)),'| b',has(w.text('b',P)),'| new one',has(w.text('c',P)),flush=True)
 seal(w.store,'old');seal(w.store,'new');w.start('a','old');w.start('c','new');go();time.sleep(6);w.put('a',P,L({}));need(lambda:w.text('b',P)==L({})==w.text('c',P),300,'first text');time.sleep(12);w.stop('b')
 subprocess.run(['/bin/cp','-Rc',w.store,OTHER],check=True);os.unlink(LINK);os.symlink(OTHER,LINK);go();time.sleep(15);b_sends(L(B));time.sleep(3)
 if not late:give();need(lambda:w.text('a',P)==L(B),240,"b's first text at a") if False else time.sleep(1)
 time.sleep(20 if late else 0);w.stop('a') if not late else None
 w.put('a',P,L(A));
 if not late:w.start('a','old')
 need(lambda:w.sent('a',P),240,'a sends')
 if late:time.sleep(5);give()
 time.sleep(60);show('after the crossing');time.sleep(int(option('age','960')));b_sends(L(B2));time.sleep(3);give();time.sleep(90);show('after b sent again')
try:
 ts=[threading.Thread(target=guarded,args=('LATE' if l else 'SOON',lambda l=l:run(l))) for l in (True,False)]
 [t.start() for t in ts];[t.join() for t in ts]
finally:end_all()
