#!/usr/bin/env python3
"""⏳️ How long the turns of one native program last while many own new files wait on machine B, in the scratch fleet of base-trial.py (same sandbox, proven first).

B's git stands in for a history too long to read: the question for all names of the history sleeps 60 s, every other question is git's own. While B runs (stopped only for the moment of writing) it gets <files> new files of 2 kB (`--kind=fresh`: written now; `--kind=old`: with a time far before the last commit, which stay held under both programs; `--kind=before`: written while B is down before the program's first start there, which the list of the first start must hold; `--kind=silent`: the same on a machine that finds no seal of its program and only receives, whose seal comes back after 20 s: the program that looks again begins to send, and nothing old may leave). B joins a store that has another machine, so the program takes that list; more than 500 new files are confirmed as an operator would, unless `--confirm=no` shows the brake. Then, for <seconds>: every slow turn B's log names, how many of the files are sent and how many lie on A, resident memory of B, and every 60 s one ordinary edit on B and one on A with the time each needs to reach the other. The numbers are of scratch folders on this machine's own disk, not of the network store: only old against new on the same data can be compared.
Usage: TRIAL=rounds-trial.py zsh base-trial.sh <native program> <new scratch folder> --expect=today|repaired --files=<n> [--kind=fresh|old|before|silent] [--confirm=no] [--seconds=600]"""
import os,re,statistics,sys
here=os.path.dirname(os.path.abspath(__file__));source=open(here+'/base-trial.py',encoding='utf8').read();exec(compile(source[:source.index('\ndef text(')],'base-trial.py','exec'))
option=lambda name,default:next((a.split('=',1)[1] for a in sys.argv if a.startswith(f'--{name}=')),default)
count,kind,seconds=int(option('files','6000')),option('kind','fresh'),int(option('seconds','600'))
os.makedirs(f'{S}/bin');slow_git=f'{S}/bin/git';open(slow_git,'w').write('#!/bin/sh\necho "$(date +%T) $*" | cut -c1-1500 >> "'+S+'/git-asked"\ncase " $* " in *" --name-only "*) sleep 60 ;; esac\nexec /usr/bin/git "$@"\n');os.chmod(slow_git,0o755)
def sent(prefix):
 where=f'{S}/store/v1/origins/scratch-b/segments'
 return sum((read(f'{where}/{n}') or '').count(f'"{prefix}') for n in os.listdir(where)) if os.path.isdir(where) else 0
exec(open(os.path.dirname(os.path.abspath(__file__))+'/resident.py',encoding='utf8').read())
memory=lambda:resident(procs['b'].pid)
arrived=lambda:sum(len(names) for _,_,names in os.walk(f'{S}/a/wait'))
def fill():
 for n in range(count):
  folder=f'{S}/b/wait/d{n//500:03}'
  if n%500==0:os.makedirs(folder)
  path=f'{folder}/{n:05}.txt';open(path,'w').write(f'{n}\n{line}')
  if kind=='old':os.utime(path,(1.6e9,1.6e9))
line='x'*2000
try:
 start('a')
 for path in ('edit-a.txt','edit-b.txt'):put('a',path,'start\n')
 if kind in('before','silent'):fill()
 if kind=='silent':time.sleep(5);os.rename(f'{root}/sealed.json',f'{root}/sealed.away')
 start('b');need(lambda:read(f'{S}/b/edit-b.txt')=='start\n',60,'the two edited files reach B');
 if kind!='silent':put('b','sent-before.txt','sent\n');need(lambda:read(f'{S}/a/sent-before.txt')=='sent\n',60,'a file of B reaches A')
 stop('b')
 start('b',SEMIO_GIT=slow_git,PATH=f'{S}/bin:/usr/bin:/bin');time.sleep(15);mark=len(read(f'{S}/b.log') or '');procs['b'].send_signal(signal.SIGSTOP)
 if kind not in('before','silent'):fill()
 if count>500 and option('confirm','yes')=='yes':open(f'{S}/b/.cache/f/new-files-confirm.json','w').write(json.dumps({'version':1,'count':count}))
 procs['b'].send_signal(signal.SIGCONT);begun=time.time();peak=0;todo=[];delays={'a':[],'b':[]};all_sent=all_there=None;step=0;turn=0;back=None
 while time.time()-begun<seconds:
  if kind=='silent' and back is None and time.time()-begun>20:os.rename(f'{root}/sealed.away',f'{root}/sealed.json');back=time.time();print('  sent while silent:',sent(''),'files')
  if time.time()-begun>=step*60 and not todo:
   turn+=1
   for t,o in (('a','b'),('b','a')):put(t,f'edit-{t}.txt',f'{t} {turn}\n');todo.append((t,o,time.time(),f'{t} {turn}\n'))
   step=int((time.time()-begun)//60)+1
  for row_ in list(todo):
   t,o,at,content=row_
   if read(f'{S}/{o}/edit-{t}.txt')==content:delays[t].append(time.time()-at);todo.remove(row_)
  if int(time.time()*2)%10==0:
   peak=max(peak,memory())
   if all_sent is None and sent('wait/')>=count:all_sent=time.time()-begun
   if all_there is None and arrived()>=count:all_there=time.time()-begun
  if procs['b'].poll() is not None:sys.exit('B ended by itself')
  time.sleep(0.2)
 log=(read(f'{S}/b.log') or '')[mark:];turns=[int(n)/1000 for n in re.findall(r'"event":"slow-turn","milliseconds":(\d+)',log)]
 show=lambda v:f'middle {statistics.median(v):.1f} s, longest {max(v):.1f} s, {len(v)} of them' if v else 'none'
 print(f'RESULT {expect} files={count} kind={kind} watched={seconds} s')
 print('  slow turns (over 0.5 s):',show(turns),'| together',round(sum(turns)),'s')
 if kind=='silent':print('  B says it found its seal:','daemon.sealed' in log or '"sealed"' in log)
 print('  waiting files sent at the end:',sent('wait/'),'| all sent after',f'{all_sent:.0f} s' if all_sent else 'not in this time')
 print('  waiting files on A at the end:',arrived(),'| all there after',f'{all_there:.0f} s' if all_there else 'not in this time')
 print('  edit on A reaches B:',show(delays['a']),'| still on the way:',sum(r[0]=='a' for r in todo))
 print('  edit on B reaches A:',show(delays['b']),'| still on the way:',sum(r[0]=='b' for r in todo))
 print('  memory of B: highest',peak,'MB, at the end',memory(),'MB')
 for l in [l for l in log.splitlines() if 'A loop turn took' in l][-3:]:print('  last turns:',re.search(r'A loop turn took[^"]*',l)[0][:300])
except RuntimeError as error:print('STOPPED',error);sys.exit(1)
finally:
 for p in procs.values():
  try:os.killpg(p.pid,signal.SIGKILL)
  except OSError:pass
  p.wait()
