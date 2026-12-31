#!/usr/bin/env python3
"""🧪️ Two scratch replica daemons of one native program: which base a put carries after the machine merged or kept a file (the `kept row` fault), beside ordinary puts.

Started by `base-trial.sh` inside its sandbox. B's change is written while B's daemon is down and kept unsent by a held row in B's conflict log (the rows a change group writes); releasing it and a hint let B publish.
Case 7: B starts while the seal in the store cannot be read; it says so, sends nothing, and sends once the seal can be read again.
Case 10: B's git does not answer the question for the committed history (a stand-in behind `SEMIO_GIT` that waits for a file); an edit and present new work must leave, a leftover of an old folder and a file whose deletion the fleet knows must stay and be named in B's attestation.
Case 6 is the other fault: what becomes of an unsent edit when an incoming version arrives after the program has stored a copy of it. Its hold is the one of a change group: a `held` row in `.cache/f/conflicts/events.jsonl`,
written by the TypeScript change-group module through `appendConflictEventsV1` and obeyed by the native publish pass (`follow::holds::conflicted`); it is neither the native conflict hold opt-in nor `build/🚉️land/✋️hold`.
Case 11: a turn of more than 120 s of work is no sleep: B gets thousands of new files at once until a turn lasts that long (the repaired program may split it). A real sleep cannot be tried on the hub: a stopped process is woken after 22 to 29 s there (measured 30 December); the unit vectors of `turn-gap.json` hold that half.
`--cases=` takes any of 1-5, 6, 7, 10 and 11; without it all run (7 only for the repaired program). 6d (no hold, the daemon killed during a publish pass) does not show the fault: it is kept as a control, and what A holds at its end is not judged.

B must not have hashed its change before the incoming version is applied (a stored copy of it makes this program take the incoming version over it); a daemon that starts folds the journals and applies first.
"""
import datetime,hashlib,json,os,re,shutil,signal,socket,subprocess,sys,time

binary,S=sys.argv[1],sys.argv[2]
expect=next((a.split('=',1)[1] for a in sys.argv[3:] if a.startswith('--expect=')),None)
if expect not in ('today','repaired'):sys.exit('--expect=today or --expect=repaired')

def refused(name,action):
 try:action()
 except PermissionError:print(f'  refused: {name}');return True
 except OSError as error:
  if error.errno in (1,13):print(f'  refused: {name}');return True
  print(f'  NOT PROVEN: {name}: {error}');return False
 print(f'  NOT REFUSED: {name}');return False

def first_file(folder):
 for dp,_,fs in os.walk(folder):
  for f in sorted(fs):
   p=os.path.join(dp,f)
   if os.path.isfile(p) and not os.path.islink(p):return p
 return None

chosen=next((a.split('=',1)[1] for a in sys.argv[3:] if a.startswith('--cases=')),'1-5,6,7,10,11' if expect=='repaired' else '1-5,6,10,11').split(',')
if not set(chosen)<={'1-5','6','7','10','11'}:sys.exit('--cases= out of 1-5, 6, 7, 10 and 11')

def preflight():
 print('proof of the sandbox, before anything starts (append opens write nothing):')
 home=os.path.expanduser('~');results=[]
 for name,folder in (('real store: native record','/Users/Shared/semio-store/v1/native'),('real store: journals','/Users/Shared/semio-store/v1/origins'),('real entry folder',f'{home}/Library/Application Support/semio/fleet/entry'),('fleet host',f'{home}/Library/Application Support/semio/fleet/host'),('LaunchAgents',f'{home}/Library/LaunchAgents')):
  target=first_file(folder)
  if target is None:print(f'  NOT PROVEN: {name}: no existing file below {folder}');results.append(False);continue
  results.append(refused(f'write into {name}',lambda:os.close(os.open(target,os.O_WRONLY|os.O_APPEND))))
 results.append(refused('create a file in the real store',lambda:os.close(os.open('/Users/Shared/semio-store/base-trial-probe',os.O_WRONLY|os.O_CREAT|os.O_EXCL))))
 results.append(refused('run launchctl',lambda:subprocess.run(['/bin/launchctl','version'],capture_output=True)))
 results.append(refused('reach another machine (IP connect)',lambda:socket.create_connection(('192.0.2.1',22),timeout=2)))
 results.append(refused('signal a process outside the sandbox (signal 0 to pid 1)',lambda:os.kill(1,0)))
 return all(results)

if not preflight():sys.exit(3)
if '--preflight-only' in sys.argv:sys.exit(0)
now=datetime.datetime.now()
if (now.hour,now.minute)>=(0,18) and (now.hour,now.minute)<(0,50):sys.exit('not between 00:18 and 00:50')

for d in ('home','a','b','store/v1/native/darwin-aarch64/x'):os.makedirs(f'{S}/{d}')
B=f'{S}/store/v1/native/darwin-aarch64/x/repo';shutil.copy(binary,B);os.chmod(B,0o755)
raw=open(B,'rb').read();digest=hashlib.sha256(b'scratch').hexdigest();root=f'{S}/store/v1/bootstrap/code/{digest}'
os.makedirs(f'{root}/files/bin');shutil.copy(B,f'{root}/files/bin/repo-darwin-aarch64')
json.dump({"createdMs":1,"digest":digest,"moduleRoot":"m","version":1,"files":[{"bytes":len(raw),"executable":True,"path":"bin/repo-darwin-aarch64","sha256":hashlib.sha256(raw).hexdigest()}]},open(f'{root}/sealed.json','w'))
env={'HOME':f'{S}/home','PATH':'/usr/bin:/bin','TMPDIR':S,'SEMIO_REPO_SELF_REINSTALL':'off'}
print(f'program {hashlib.sha256(raw).hexdigest()[:8]}, expectation: {expect}')

def git(t,*a):subprocess.run(['/usr/bin/git','-C',f'{S}/{t}','-c','user.name=t','-c','user.email=t@t','-c','commit.gpgsign=false','-c','core.hooksPath=/dev/null',*a],check=True,capture_output=True,env=env)
for t in 'ab':
 git(t,'init','-q');git(t,'config','core.fsmonitor','false');open(f'{S}/{t}/.gitignore','w').write('.cache/\n');open(f'{S}/{t}/seed.txt','w').write('seed\n');git(t,'add','-A');git(t,'commit','-qm','seed')
def rep(*a):
 done=subprocess.run([B,'--language=en','replica',*a],env=env,cwd=S,capture_output=True,text=True,timeout=60)
 if done.returncode:sys.exit(f'replica {a[0]} failed: {done.stdout[-500:]}{done.stderr[-500:]}')
rep('seed','--group','g1','--origin','scratch-a','--store',f'{S}/store','--worktree',f'{S}/a');rep('join','--group','g1','--origin','scratch-b','--store',f'{S}/store','--worktree',f'{S}/b')

procs={}
def start(t,**more):
 procs[t]=subprocess.Popen([B,'--language=en','replica','run','--worktree',f'{S}/{t}','--store',f'{S}/store'],env={**env,**more},cwd=S,stdout=open(f'{S}/{t}.log','a'),stderr=subprocess.STDOUT,start_new_session=True)
 print(f'  daemon {t}: pid {procs[t].pid}')
def stop(t):
 p=procs.pop(t);p.send_signal(signal.SIGTERM)
 try:p.wait(25)
 except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);p.wait()

def read(path):
 try:return open(path,errors='replace').read()
 except OSError:return None
def put(t,path,text):open(f'{S}/{t}/{path}','w').write(text)
sha=lambda text:None if text is None else hashlib.sha256(text.encode()).hexdigest()
def events(path,origin):
 out=[];folder=f'{S}/store/v1/origins/{origin}/segments'
 for name in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
  for line in open(f'{folder}/{name}',errors='replace'):
   try:event=json.loads(line)
   except ValueError:continue
   if event.get('path')==path:out.append(event)
 return out
def until(condition,limit):
 begun=time.time()
 while time.time()-begun<limit:
  if condition():return True
  time.sleep(0.05)
 return False
def need(condition,limit,what):
 if not until(condition,limit):raise RuntimeError(f'not reached within {limit} s: {what}')
def conflict(t,event,path,held):
 folder=f'{S}/{t}/.cache/f/conflicts';os.makedirs(folder,exist_ok=True)
 row={"event":event,"path":path,"hlc":"trial-"+path,"sha256":"0"*64,"base":None,"local":None,"reason":"change-group","held":held,"atMs":int(time.time()*1000)}
 open(f'{folder}/events.jsonl','a').write(json.dumps(row,separators=(',',':'))+'\n')
def release(t,path):
 conflict(t,'conflict-resolved',path,True)
 folder=f'{S}/{t}/.cache/f/hints';os.makedirs(folder,exist_ok=True);open(f'{folder}/.trial','w').write(path);os.rename(f'{folder}/.trial',f'{folder}/trial-{time.time_ns()}.hint')
def lost(t):return sum(len([f for f in fs if f!='.lost.json']) for _,_,fs in os.walk(f'{S}/{t}/.cache/f/lost'))
def held(t,content):
 for name in ('boot/stale-holds.json','held-stale.jsonl'):
  text=read(f'{S}/{t}/.cache/f/{name}')
  if text and content in text:return True
 return False

def text(changes={}):return ''.join(f'{changes.get(n,f"line {n} of the original")}\n' for n in range(1,31))
rows=[]
def row(case,what,found,expected,verdict,good=True):rows.append((case,what,found,expected,verdict,'ok' if found==expected and good else 'DIFFERS'))

def diverge(number,mine_line,kept):
 path=f'case{number}.txt';v0=text();va=text({1:'line 1 changed by A'});vb=text({mine_line:f'line {mine_line} changed by B'})
 put('a',path,v0);need(lambda:read(f'{S}/b/{path}')==v0,30,f'{path} reaches b');time.sleep(2)
 stop('b');conflict('b','conflict-detected',path,True)
 put('a',path,va);need(lambda:any(e.get('sha256')==sha(va) for e in events(path,'scratch-a')),30,f"A's version of {path} published")
 time.sleep(1.2);before=lost('b');put('b',path,vb);start('b')
 if kept:need(lambda:lost('b')>before,30,f'B set the incoming {path} aside')
 else:need(lambda:read(f'{S}/b/{path}')==text({1:'line 1 changed by A',mine_line:f'line {mine_line} changed by B'}),30,f'B merged {path}')
 time.sleep(3)
 return path,v0,va

def judge(number,label,path,v0,va,expected):
 release('b',path)
 if not until(lambda:events(path,'scratch-b'),30):row(number,label,'no put',expected,'-');return None
 event=events(path,'scratch-b')[0];found={None:'none',sha(va):"A's version",sha(v0):'original'}.get(event.get('base'),'other '+str(event.get('base'))[:8])
 time.sleep(6)
 content=event.get('sha256');a=sha(read(f'{S}/a/{path}'))
 verdict='taken' if a==content else 'held' if held('a',content) else 'not taken (A keeps its own)' if a==sha(va) else 'A has other content'
 row(number,label,found,expected,verdict,number.startswith('3') or verdict=='taken')
 return event

want=lambda today,repaired:today if expect=='today' else repaired

kept_rows=[]
blob=lambda content:f'{S}/store/v1/blobs/{sha(content)[:2]}/{sha(content)}'
def lost_texts(t,path):
 name=os.path.basename(path)
 return [read(os.path.join(dp,f)) for dp,_,fs in os.walk(f'{S}/{t}/.cache/f/lost') for f in fs if f==name]

def case6(label,mine_line,how):
 path=f'case6{label}.txt';mine={mine_line:f'line {mine_line} changed by B in 6{label}'};theirs={1:f'line 1 changed by A in 6{label}'};own=lambda changes:f'case 6{label}\n'+text(changes)
 v0=own({});va=own(theirs);vb=own(mine);both=own({**theirs,**mine})
 named={v0:'original',va:"A's version",vb:"B's edit"}
 if mine_line!=1:named[both]='merged'
 name=lambda content:'no file' if content is None else named.get(content,'other')
 holds=not how.startswith('no hold');put('a',path,v0);need(lambda:read(f'{S}/b/{path}')==v0,60,f'{path} reaches b');time.sleep(2 if holds else 15)
 if holds:conflict('b','conflict-detected',path,True)
 if how=='held':
  put('b',path,vb);need(lambda:os.path.exists(blob(vb)),30,f'B stored a copy of its held edit of {path}')
 elif how.startswith('no hold'):
  procs['b'].send_signal(signal.SIGSTOP)
  try:
   os.makedirs(f'{S}/b/fill6',exist_ok=True)
   for n in range(3000):put('b',f'fill6/{n:05}.txt',f'filler {n}\n')
   put('b',path,vb)
  finally:procs['b'].send_signal(signal.SIGCONT)
  begun=time.time()
  while not os.path.exists(blob(vb)):
   if time.time()-begun>60:raise RuntimeError(f'B never stored a copy of {path}')
   time.sleep(0.002)
  p=procs.pop('b');os.killpg(p.pid,signal.SIGKILL);p.wait()
 else:
  stop('b');put('b',path,vb)
  if how.endswith('by hand'):os.makedirs(os.path.dirname(blob(vb)),exist_ok=True);shutil.copy(f'{S}/b/{path}',blob(vb))
 copy='yes' if os.path.exists(blob(vb)) else 'no';unsent=not events(path,'scratch-b')
 before=len(lost_texts('b',path));put('a',path,va);need(lambda:any(e.get('sha256')==sha(va) for e in events(path,'scratch-a')),30,f"A's version of {path} published")
 if 'b' not in procs:start('b')
 need(lambda:read(f'{S}/b/{path}')!=vb or len(lost_texts('b',path))>before,60,f'B applied the incoming {path}')
 time.sleep(4);file_=name(read(f'{S}/b/{path}'));lost_=sorted({name(content) for content in lost_texts('b',path)})
 if holds:release('b',path)
 else:os.makedirs(f'{S}/b/.cache/f/hints',exist_ok=True);open(f'{S}/b/.cache/f/hints/trial-{time.time_ns()}.hint','w').write(path)
 until(lambda:events(path,'scratch-b'),15 if holds else 90);time.sleep(5)
 sent=events(path,'scratch-b');a_end=name(read(f'{S}/a/{path}'))
 if sent:
  content=next((n for c,n in named.items() if sha(c)==sent[-1].get('sha256')),'other');base={None:'none',sha(va):"A's version",sha(v0):'original'}.get(sent[-1].get('base'),'other');sends=f'{content}, base {base}'
 else:sends='nothing'
 replaced=("A's version","B's edit","nothing")
 today={label_:('merged','merged, base none') for label_ in 'cd'}.get(label,("A's version",'nothing'))
 repaired={'b':("B's edit","B's edit, base original")}.get(label,('merged',"merged, base A's version"))
 expected=want(today,repaired)
 good=unsent and (file_,sends)==expected and copy==('no' if label=='c' else 'yes') and (expect=='repaired' or (lost_==["B's edit"] and (label=='d' or a_end==("merged" if label=='c' else "A's version"))))
 kept_rows.append((f'6{label}',how,copy,file_,', '.join(lost_) or 'nothing',sends,a_end,f'{expected[0]}; {expected[1]}','ok' if good else 'DIFFERS'))
def case7():
 path='case7.txt';v0=text();v1=text({5:'line 5 changed by B while the store was unread'})
 put('a',path,v0);need(lambda:read(f'{S}/b/{path}')==v0,60,f'{path} reaches b');time.sleep(2)
 stop('b');seal=f'{root}/sealed.json';os.chmod(seal,0);mark=len(read(f'{S}/b.log') or '')
 try:
  start('b');said=until(lambda:'could not be read' in (read(f'{S}/b.log') or '')[mark:],60)
  put('b',path,v1);time.sleep(15);early=len(events(path,'scratch-b'))
 finally:os.chmod(seal,0o644)
 sent=until(lambda:events(path,'scratch-b'),240);arrived=sent and until(lambda:read(f'{S}/a/{path}')==v1,30)
 row('7','store unreadable at the start',f"{'said unread' if said else 'silent'}, {early} sent while unread, {'sent afterwards' if sent else 'never sent'}",'said unread, 0 sent while unread, sent afterwards','taken' if arrived else 'NOT taken',bool(arrived))

def case10():
 v0,v1=text(),text({5:'line 5 changed by B while git is slow'});known,fresh,old,gone=(f'case10-{n}.txt' for n in ('known','fresh','leftover','deleted'))
 for path in (known,gone):put('a',path,v0+path)
 need(lambda:all(read(f'{S}/b/{path}')==v0+path for path in (known,gone)),60,'the files of case 10 reach b');time.sleep(2)
 os.remove(f'{S}/a/{gone}');need(lambda:not os.path.exists(f'{S}/b/{gone}'),60,'the deletion reaches b');stop('b')
 slow,answers=f'{S}/slow-git',f'{S}/git-answers'
 open(slow,'w').write(f'#!/bin/sh\ncase " $* " in *..*) ;; *" --name-only "*) while [ ! -e "{answers}" ]; do sleep 0.2; done ;; esac\nexec /usr/bin/git "$@"\n');os.chmod(slow,0o755)
 start('b',SEMIO_GIT=slow);time.sleep(5)
 put('b',known,v1);put('b',fresh,'present work\n');put('b',old,'work of an old folder\n');os.utime(f'{S}/b/{old}',(1.6e9,1.6e9));put('b',gone,'deleted work, a little changed\n')
 edit=until(lambda:events(known,'scratch-b'),60);new=until(lambda:events(fresh,'scratch-b'),120);time.sleep(30)
 stayed='leftover '+('SENT' if events(old,'scratch-b') else 'held')+', deleted file '+('SENT AGAIN' if events(gone,'scratch-b') else 'held')
 def named():
  try:faults=json.load(open(f'{S}/store/v1/origins/scratch-b/attest.json')).get('faults') or []
  except (OSError,ValueError):return False
  return any(f.get('kind')=='history-wait' and any(p in json.dumps(f,ensure_ascii=False) for p in (old,gone)) for f in faults)
 told=until(named,120);arrived=new and until(lambda:read(f'{S}/a/{fresh}')=='present work\n',30)
 row('10','git gives no answer',f"edit {'sent' if edit else 'held'}, new work {'sent' if new else 'held'}, {stayed}, {'named' if told else 'silent'}",want('edit sent, new work held, leftover held, deleted file SENT AGAIN, silent','edit sent, new work sent, leftover held, deleted file held, named'),'taken' if arrived else 'NOT taken',arrived or expect=='today')
 open(answers,'w').close()

def sent_b(folder):
 where=f'{S}/store/v1/origins/scratch-b/segments'
 return sum((read(f'{where}/{n}') or '').count(f'"{folder}/') for n in os.listdir(where)) if os.path.isdir(where) else 0

def case11():
 inside=None;longest=0
 for attempt,count in enumerate((7000,12000,18000)):
  folder=f'fill11-{attempt}';mark=len(read(f'{S}/b.log') or '');os.makedirs(f'{S}/new11/{folder}')
  for n in range(count):open(f'{S}/new11/{folder}/{n:05}.txt','w').write(f'filler {attempt} {n}\n')
  os.rename(f'{S}/new11/{folder}',f'{S}/b/{folder}');need(lambda:sent_b(folder)>=count,1500,f'B sends all of {folder}');time.sleep(10)
  said=(read(f'{S}/b.log') or '')[mark:];longest=max([int(n) for n in re.findall(r'"event":"slow-turn","milliseconds":(\d+)',said)],default=0)
  inside='resumed' if '(gap)' in said else 'not resumed'
  if longest>=120000 or expect=='repaired':break
 row('11','thousands of new files sent',inside,want('resumed','not resumed'),f'longest turn {longest/1000:.0f} s',longest>=120000 or expect=='repaired')

try:
 start('a');start('b');time.sleep(3)
 if '1-5' in chosen:
  path,v0,va=diverge(1,20,False);judge('1','merged: B publishes the merge',path,v0,va,want('none',"A's version"))
  path,v0,va=diverge(2,20,False);put('b',path,text({1:'line 1 changed by A',10:'line 10 changed by B after the merge',20:'line 20 changed by B'}));time.sleep(1);judge('2','merged, edited once more before it is sent',path,v0,va,want('none',"A's version"))
  path,v0,va=diverge(4,20,False);stop('b');start('b');time.sleep(5);judge('4','merged, B restarted before it sends',path,v0,va,want('none',"A's version"))
  path,v0,va=diverge(3,1,True);event=judge('3','kept: same line, B keeps its own',path,v0,va,want('none','original'))
  counted=lambda:len(events(path,'scratch-a'))+len(events(path,'scratch-b'));after=counted();time.sleep(120);more=counted()-after
  final={t:read(f'{S}/{t}/{path}') for t in 'ab'}
  named={sha(va):"A's",sha(text({1:'line 1 changed by B'})):"B's",sha(v0):'the original'}
  row('3b','no bouncing for 120 s after B\'s put',f'{more} further events','0 further events',f"A holds {named.get(sha(final['a']),'other')} text, B holds {named.get(sha(final['b']),'other')} text")

  path='plain.txt';v0=text();v1=text({5:'line 5 changed by B'})
  put('a',path,v0);need(lambda:read(f'{S}/b/{path}')==v0,30,'plain file reaches b');time.sleep(2);put('b',path,v1)
  need(lambda:events(path,'scratch-b'),30,'B publishes the plain change');ok=until(lambda:read(f'{S}/a/{path}')==v1,20)
  row('5a','ordinary change',{sha(v0):"A's version",None:'none'}.get(events(path,'scratch-b')[-1].get('base'),'other'),"A's version",'taken' if ok else 'NOT taken',ok)
  new='made-by-b.txt';put('b',new,'new\n');need(lambda:events(new,'scratch-b'),30,'B publishes the new file');ok=until(lambda:read(f'{S}/a/{new}')=='new\n',20)
  row('5b','new file','none' if events(new,'scratch-b')[-1].get('base') is None else 'other','none','taken' if ok else 'NOT taken',ok)
  time.sleep(2);os.remove(f'{S}/b/{path}');need(lambda:any(e.get('operation')=='delete' for e in events(path,'scratch-b')),30,'B publishes the deletion');ok=until(lambda:not os.path.exists(f'{S}/a/{path}'),20)
  row('5c','deletion',{sha(v1):'the deleted version',None:'none'}.get(events(path,'scratch-b')[-1].get('base'),'other'),'the deleted version','taken' if ok else 'NOT taken',ok)
 if '6' in chosen:
  for label,mine_line,how in (('a',20,'held'),('b',1,'held'),('c',20,'held, edited while B is down'),('e',20,'as c, copy put into the store by hand'),('d',20,'no hold, publish pass ended')):case6(label,mine_line,how)
 if '7' in chosen:case7()
 if '10' in chosen:case10()
 if '11' in chosen:case11()
except RuntimeError as error:
 rows.append(('-','the trial stopped',str(error),'-','-','DIFFERS'))
finally:
 for p in procs.values():
  try:os.killpg(p.pid,signal.SIGKILL)
  except OSError:pass
  p.wait()
 print('daemons ended:',[(p.pid,p.returncode) for p in procs.values()])
 print('fsmonitor daemons left on a scratch repository:',[r for r in 'ab' if subprocess.run(['/usr/bin/git','-C',f'{S}/{r}','fsmonitor--daemon','status'],capture_output=True,env=env).returncode==0])

def table(head,body):
 widths=[max(len(str(r[i])) for r in [head,*body]) for i in range(len(head))]
 for r in [head,*sorted(body)]:print('  '.join(str(c).ljust(w) for c,w in zip(r,widths)).rstrip())
if rows:table(('case','put','base found','base expected','receiver',''),rows)
if kept_rows:table(('case','B\'s edit is unsent','stored copy','B\'s file after','under lost/','B sends then','A at the end','expected (B\'s file; sends)',''),kept_rows)
every=rows+kept_rows;failed=sum(r[-1]!='ok' for r in every);expected_count=(8 if '1-5' in chosen else 0)+(5 if '6' in chosen else 0)+(1 if '7' in chosen else 0)+(1 if '10' in chosen else 0)+(1 if '11' in chosen else 0)
print(f'{len(every)-failed} of {expected_count} as expected for --expect={expect}')
sys.exit(1 if failed or len(every)!=expected_count else 0)
