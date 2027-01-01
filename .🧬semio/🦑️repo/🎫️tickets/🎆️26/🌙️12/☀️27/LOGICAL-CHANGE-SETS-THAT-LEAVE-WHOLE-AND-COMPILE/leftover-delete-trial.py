#!/usr/bin/env python3
"""🗑️ A file that a Mac still has, the hub no longer has and no journal names: how does its deletion reach the Mac? Two scratch machines with the program the Macs run (a = hub, b = Mac), in the sandbox of base-trial.sh.

TRIAL=leftover-delete-trial.py zsh base-trial.sh <program> <new scratch folder> --expect=today
a) the landing deletes a path the hub does not have, and gives a hint for it. b) the hub gets the file with exactly the Mac's text, sends it, then deletes it. c) as b, but the Mac has another text of its own there."""
import os,sys
T=os.path.dirname(os.path.abspath(__file__));src=open(T+'/base-trial.py',encoding='utf8').read();cut=src.index("\ntry:\n start('a')");argv=sys.argv[:];sys.argv=[argv[0],argv[1],argv[2],'--expect=today','--cases=6'];exec(src[:cut]);bad=0
def old(t,path,text):
 os.makedirs(os.path.dirname(f'{S}/{t}/{path}'),exist_ok=True);open(f'{S}/{t}/{path}','w').write(text);os.utime(f'{S}/{t}/{path}',(1.6e9,1.6e9))
def hint(t,path):
 d=f'{S}/{t}/.cache/f/hints';os.makedirs(d,exist_ok=True);open(f'{d}/.trial','w').write(path);os.rename(f'{d}/.trial',f'{d}/trial-{time.time_ns()}.hint')
def say(case,path):print(f"RESULT {case} | sent by the hub: {[(e.get('operation'),str(e.get('sha256'))[:8]) for e in events(path,'scratch-a')] or 'nothing'} | sent by the Mac: {[(e.get('operation'),str(e.get('sha256'))[:8]) for e in events(path,'scratch-b')] or 'nothing'} | file on the Mac: {'GONE' if read(f'{S}/b/{path}') is None else 'still there'} | on the hub: {'there' if os.path.exists(f'{S}/a/{path}') else 'absent'} | aside on the Mac: {len(lost_texts('b',path))}",flush=True)
try:
 for c in 'abc':old('b',f'folder-{c}/left.txt',f'leftover {c}\n')
 start('a');start('b');time.sleep(20)
 for c in 'abc':say(f'{c} before',f'folder-{c}/left.txt')
 p='folder-a/left.txt';hint('a',p);time.sleep(25);say('a) delete what the hub does not have',p)
 for c,text in (('b','leftover b\n'),('c','another text by the hub\n')):
  p=f'folder-{c}/left.txt';os.makedirs(f'{S}/a/folder-{c}',exist_ok=True);open(f'{S}/a/{p}','w').write(text);need(lambda:events(p,'scratch-a'),60,f'the hub sends {p}');time.sleep(10);say(f'{c}) brought to the hub',p);os.remove(f'{S}/a/{p}');until(lambda:any(e.get('operation')=='delete' for e in events(p,'scratch-a')),60);until(lambda:read(f'{S}/b/{p}') is None,20);say(f'{c}) then deleted on the hub',p)
 stop('b');start('b');time.sleep(15)
 for c in 'abc':say(f'{c} after a new start of the Mac',f'folder-{c}/left.txt')
except RuntimeError as error:print('THE TRIAL STOPPED:',error);bad=1
finally:
 for p in procs.values():
  try:os.killpg(p.pid,signal.SIGKILL)
  except OSError:pass
  p.wait()
sys.exit(bad)
