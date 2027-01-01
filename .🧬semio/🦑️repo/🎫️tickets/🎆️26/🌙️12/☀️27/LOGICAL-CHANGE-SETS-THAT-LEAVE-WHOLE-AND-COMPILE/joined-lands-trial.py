#!/usr/bin/env python3
"""🩹️ g1-m01's case with today's program: a's text and b's own stand apart (b's sending on an old base was refused). The joined text is landed on a third Mac (the hub), built on a's. Does b take it?

TRIAL=joined-lands-trial.py zsh base-trial.sh <new program> <new scratch folder> --expect=today --old=<fb1d489b> [--age=960]
Files: same = b's text as it sent it; on = b has written on since, unsent at that moment; clash = b has written on at the very place of a's lines."""
import os,sys,time
T0=os.path.dirname(os.path.abspath(__file__));src=open(T0+'/program-trial.py',encoding='utf8').read();exec(src[:src.index('def spread_setup():')])
L=lambda d:''.join(d.get(i,f'line {i}\n') for i in range(60));w=World('lands','a','b');LINK=f'{w.root}/store-of-b';os.symlink(w.store,LINK);P=('same.ts','on.ts','clash.ts')
scratch_tree(w.tree('hub'));replica('old','join','--group','g1','--origin',w.origin('hub'),'--store',w.store,'--worktree',w.tree('hub'))
A={10:'a 1\n',11:'a 2\n',12:'a 3\n'};B={50:'b own\n'};JOINED=L({**A,**B})
has=lambda t:f"a's {sum(x in (t or '') for x in A.values())} of 3, b's {'yes' if 'b own' in (t or '') else 'NO'}, b's later {'yes' if 'b later' in (t or '') else 'no'}"
def go_b():start('lands-b',PROGRAM['old'],w.tree('b'),LINK,f'{w.root}/b.log')
def blind():
 # b goes on with the store as it was BEFORE a's change: it is behind and does not know it
 global OTHER;OTHER=f'{w.root}/store-before';subprocess.run(['/bin/cp','-Rc',w.store,OTHER],check=True);os.unlink(LINK);os.symlink(OTHER,LINK)
def sees_again():
 # what b sent meanwhile reaches the real store, and b reads that one again
 o=w.origin('b')
 for d,_,fs in os.walk(f'{OTHER}/v1/blobs'):
  for f in fs:
   t=f'{w.store}/v1/blobs/'+os.path.relpath(f'{d}/{f}',f'{OTHER}/v1/blobs')
   if not os.path.exists(t):os.makedirs(os.path.dirname(t),exist_ok=True);shutil.copy2(f'{d}/{f}',t)
 shutil.copytree(f'{OTHER}/v1/origins/{o}',f'{w.store}/v1/origins/{o}',dirs_exist_ok=True)
 for h in os.listdir(f'{w.store}/v1/heads'):
  if h.startswith(o+'_'):os.unlink(f'{w.store}/v1/heads/{h}')
 for h in os.listdir(f'{OTHER}/v1/heads'):
  if h.startswith(o+'_'):shutil.copy2(f'{OTHER}/v1/heads/{h}',f'{w.store}/v1/heads/{h}')
 os.unlink(LINK);os.symlink(w.store,LINK)
try:
 seal(w.store,'old');[w.start(t,'old') for t in ('a','hub')];go_b();time.sleep(6)
 for p in P:w.put('a',p,L({}))
 need(lambda:all(w.text(t,p)==L({}) for t in ('b','hub') for p in P),300,'first texts everywhere');time.sleep(15);w.stop('b');blind()
 for p in P:w.put('a',p,L(A))
 need(lambda:all(w.text('hub',p)==L(A) for p in P),300,"a's text at the hub");print("a's text lies since",time.strftime('%T'),flush=True);time.sleep(int(option('age','960')))
 go_b();time.sleep(20)
 for p in P:w.put('b',p,L(B))
 o=w.store;w.store=OTHER;need(lambda:all(w.sent('b',p,L(B)) for p in P),240,'b sends on its old base');w.store=o;time.sleep(3);w.stop('b');sees_again();time.sleep(60);go_b();time.sleep(150)
 for p in P:print('APART',p,'| at a:',has(w.text('a',p)),'| at b:',has(w.text('b',p)),'| b sent',[str(e.get('base'))[:8] for e in w.sent('b',p)],flush=True)
 w.put('b','on.ts',L({**B,30:'b later\n'}));w.put('b','clash.ts',L({**B,11:'b later\n'}));time.sleep(1)
 for p in P:w.put('hub',p,JOINED)
 time.sleep(180)
 for p in P:print('RESULT',p,'| at a:',has(w.text('a',p)),'| at b:',has(w.text('b',p)),'| at the hub:',has(w.text('hub',p)),'| same everywhere',w.text('a',p)==w.text('b',p)==w.text('hub',p),"| b's findings",[(w.finding('b',k) or '')[:120] for k in ('stale-put-held','stale-base-write') if w.finding('b',k)],flush=True)
finally:end_all()
