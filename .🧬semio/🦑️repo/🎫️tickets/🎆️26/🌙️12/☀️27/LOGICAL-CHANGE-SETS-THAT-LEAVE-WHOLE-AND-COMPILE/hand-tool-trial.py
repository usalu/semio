#!/usr/bin/env python3
"""🧪️ The one script a person runs on the first Mac (`new-sync-by-hand.zsh`: check, lay, look, back) with the real programs, on scratch machines.

TRIAL=hand-tool-trial.py zsh base-trial.sh <new program> <new scratch folder below H> --expect=today --old=<fb1d489b program> [--part=main|release]
`b` is laid out as a Mac: an entry folder with `native/repo`, `repo.digest` and `entry.json`, the repo's real holds file and `machine.json`, a service run by a stand-in for launchctl that stamps the log lines as the boot program does and restarts what ends, and a stand-in for ps (the fence refuses the real one, it is set-uid).
`main`: check, lay, look, back with five unsent files on `b`; `back` killed after each of its steps and with a switch that cannot be written; what the old program sends once its sync is on again; a second laying. `b` holds its work the way a silent Mac does: the old program's seal is away from the store while it starts.
`release`: a published, promoted release of the old program, dated after the laying, lies in the store; the new program must not take it while the holds file holds this Mac, over its takeover dwell and a restart; with the same holds file releasing the Mac the same running program must take it."""
import json,os,signal,subprocess,sys,time
exec(open(os.path.dirname(os.path.abspath(__file__))+'/trial-common.py',encoding='utf8').read())
E13='e13d499a7060d1da740774c27e1b2a0114eadde899567bc6aecf284eaca4b527'
W=f'{S}/w';STORE=f'{W}/store';A=f'{W}/a';B=f'{W}/b';ENTRY=f'{W}/Application Support/entry';NATIVE=f'{ENTRY}/native';PERSON=f'{W}/semio-new';SERVICE_LOG=f'{W}/service.log';SWITCH=f'{B}/.cache/f/sync.json';RUN=f'{W}/run'
PART=option('part','main');ORIGIN='g1-m14' if PART=='release' else 'scratch-b';ASIDE=f'{W}/seal-aside';SEALED=f'{STORE}/v1/bootstrap/code/{E13}'
HOLDS='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/🔣️holds.json';REAL_HOLDS=os.path.expanduser('~/Documents/semio/')+HOLDS
rows=[];measured={}
def row(step,what,found,good):rows.append((step,what,found,'noted' if good is None else 'passed' if good else 'FAILED'));print(f'step {step}: {what}: {found}: {rows[-1][3]}',flush=True)
def need(condition,limit,what):
 if not until(condition,limit):raise RuntimeError(f'not reached within {limit} s: {what}')
def write(path,text,mode=None):
 os.makedirs(os.path.dirname(path),exist_ok=True);open(path,'w').write(text)
 if mode:os.chmod(path,mode)
PY=sys.executable
LAUNCHCTL=f'''#!{PY} -I
import hashlib,os,signal,subprocess,sys,time
R={RUN!r};verb=sys.argv[1]
def die(when):
 try:wanted=open(R+'/die').read()
 except OSError:return
 if wanted=='restored' and verb=='print' and not os.path.exists(R+'/loaded'):
  if hashlib.sha256(open({NATIVE+'/repo'!r},'rb').read()).hexdigest()!={TODAY!r}:return
 elif wanted!=verb+':'+when:return
 os.remove(R+'/die');os.kill(int(open(R+'/tool').read()),signal.SIGKILL);sys.exit(1)
die('before')
def pid():
 try:
  p=int(open(R+'/pid').read());os.kill(p,0);return p
 except (OSError,ValueError):return None
def start():
 if pid() is None:
  p=subprocess.Popen([{PY!r},'-I',R+'/service.py'],stdin=subprocess.DEVNULL,stdout=open(R+'/service.err','a'),stderr=subprocess.STDOUT,start_new_session=True);open(R+'/pid','w').write(str(p.pid))
if verb=='print':sys.exit(0 if os.path.exists(R+'/loaded') else 113)
if verb=='bootstrap':open(R+'/loaded','w').close();start()
if verb=='kickstart':
 if not os.path.exists(R+'/loaded'):sys.exit(113)
 start()
if verb=='bootout':
 if os.path.exists(R+'/loaded'):os.remove(R+'/loaded')
 p=pid()
 if p:
  os.kill(p,signal.SIGTERM);begun=time.time()
  while pid() and time.time()-begun<45:time.sleep(0.2)
 die('after')
'''
SERVICE=f'''import datetime,hashlib,os,signal,subprocess,threading,time
R={RUN!r};child=None;ending=False
def end(*_):
 global ending
 ending=True
 if child:child.terminate()
signal.signal(signal.SIGTERM,end)
def note(line):
 with open({SERVICE_LOG!r},'a') as log:log.write(datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%dT%H:%M:%S.%f')[:-3]+'Z '+line.rstrip()+'\\n')
while not ending and os.path.exists(R+'/loaded'):
 env={{'HOME':{W+'/home-b'!r},'PATH':'/usr/bin:/bin','TMPDIR':{S+'/tmp'!r},'SEMIO_REPO_SELF_REINSTALL':'off','SEMIO_LANGUAGE':'en','SEMIO_FLEET_ENTRY_DIR':{ENTRY!r}}}
 if os.path.exists(R+'/script-daemon-after-new') and hashlib.sha256(open({NATIVE+'/repo'!r},'rb').read()).hexdigest()!={TODAY!r}:
  child=subprocess.Popen(['/bin/sleep','100000']);open({ENTRY+'/state.json'!r},'w').write('{{"child":{{"pid":%d,"native":false,"startedMs":%d}}}}'%(child.pid,time.time()*1000))
 else:child=subprocess.Popen([{NATIVE+'/repo'!r},'replica','run','--handover','--worktree',{B!r}],env=env,cwd={W!r},stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace')
 if child.stdout is None:
  while child.poll() is None and not ending:time.sleep(0.2)
  child.terminate();child.wait();continue
 note('the stand-in started the program, pid %d'%child.pid)
 def pump(stream):
  for line in stream:note(line)
 reader=threading.Thread(target=pump,args=(child.stdout,),daemon=True);reader.start()
 while child.poll() is None:
  if ending:
   try:child.wait(30)
   except subprocess.TimeoutExpired:child.kill()
  time.sleep(0.2)
 reader.join(5);note('the stand-in saw the program end with %s'%child.returncode)
 if not ending and os.path.exists(R+'/loaded'):time.sleep(5)
'''
PS=f'''#!{PY} -I
import ctypes,struct,sys,time
field,pid=sys.argv[2],int(sys.argv[4]);lib=ctypes.CDLL('/usr/lib/libproc.dylib')
def info(flavor,size):
 buffer=ctypes.create_string_buffer(size)
 if lib.proc_pidinfo(pid,flavor,ctypes.c_uint64(0),buffer,size)!=size:sys.exit(1)
 return buffer.raw
if field=='rss=':print(struct.unpack_from('Q',info(4,96),8)[0]//1024)
else:print(time.strftime('%a %b %e %H:%M:%S %Y',time.localtime(struct.unpack_from('Q',info(3,136),120)[0])))
'''
def service(verb):subprocess.run([f'{RUN}/fakectl',verb],env=environment(f'{S}/home'),timeout=90)
def framework(tree):write(f'{tree}/🧰️framework/marker.rs','// live\n')
def tool(verb,answer=''):
 env=environment(f'{W}/home-person',PATH=f'{os.path.dirname(PY)}:/usr/bin:/bin',NEW_SYNC_SCRATCH='1',NEW_SYNC_ENTRY=ENTRY,NEW_SYNC_WORKTREE=B,NEW_SYNC_STORE=STORE,NEW_SYNC_LABEL='scratch.replica',NEW_SYNC_LAUNCHCTL=f'{RUN}/fakectl',NEW_SYNC_PLIST=f'{W}/scratch.plist',NEW_SYNC_LOG=SERVICE_LOG,NEW_SYNC_PS=f'{RUN}/ps')
 env['TMPDIR']=f'{S}/tmp';begun=time.time()
 process=subprocess.Popen(['/bin/zsh',f'{PERSON}/new-sync.zsh',verb],env=env,cwd=PERSON,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True);write(f'{RUN}/tool',str(process.pid))
 try:out=process.communicate(answer,timeout=900)[0]
 except subprocess.TimeoutExpired:process.kill();out=process.communicate()[0]
 took=time.time()-begun;measured.setdefault(verb,[]).append(round(took,1));print(f'----- {verb} ({took:.0f} s, exit {process.returncode})\n{out}-----',flush=True)
 return process.returncode,out
def text(tree,path):return read(f'{tree}/{path}') or ''
def sent(path):return len(events(STORE,ORIGIN,path))
def attest():
 try:return json.loads(read(f'{STORE}/v1/origins/{ORIGIN}/attest.json'))
 except (TypeError,ValueError):return {}
def listed():
 try:body=json.loads(json.loads(read(f'{B}/.cache/f/boot/first-start.json'))['body']);return body['takes'],sorted(r[0] for r in body['rows'])
 except (TypeError,ValueError,KeyError):return 0,[]
def pids():return subprocess.run(['/usr/bin/pgrep','-f',f'{NATIVE}/repo replica run'],capture_output=True,text=True).stdout.split()
def logged(words,after=0):
 for line in (read(SERVICE_LOG) or '').splitlines():
  if words in line:
   at=time.mktime(time.strptime(line[:19],'%Y-%m-%dT%H:%M:%S'))-time.timezone
   if at>=after:return at
 return None
def lines(changes={}):return ''.join(changes.get(n,f'line {n}')+'\n' for n in range(1,13))
MINE={'join.txt':lines({2:'line 2 changed on b'}),'known1.txt':'known1 changed and unsent\n','known2.txt':'known2 changed and unsent\n','new1.txt':'new1 and unsent\n','new2.txt':'new2 and unsent\n'}
def gone():
 """Which of b's five files left b: any put of b for the path, or b's words on a."""
 return sorted(p for p,t in MINE.items() if sent(p) or (('changed on b' in text(A,p)) if p=='join.txt' else text(A,p)==t))

def layout():
 os.makedirs(W);os.makedirs(RUN)
 for tree in (A,B):scratch_tree(tree);framework(tree)
 os.makedirs(os.path.dirname(f'{B}/{HOLDS}'));shutil.copy(REAL_HOLDS,f'{B}/{HOLDS}')
 replica('old','seed','--group','g1','--origin','scratch-a','--store',STORE,'--worktree',A)
 replica('old','join','--group','g1','--origin',ORIGIN,'--store',STORE,'--worktree',B)
 seal(STORE,'old',E13)
 write(f'{RUN}/fakectl',LAUNCHCTL,0o755);write(f'{RUN}/service.py',SERVICE);write(f'{RUN}/ps',PS,0o755);write(f'{W}/scratch.plist','scratch\n')
 os.makedirs(NATIVE);shutil.copy(PROGRAM['old'],f'{NATIVE}/repo');os.chmod(f'{NATIVE}/repo',0o755);write(f'{NATIVE}/repo.digest',E13);write(f'{ENTRY}/entry.json','{}')
 os.makedirs(PERSON);shutil.copy(PROGRAM['new'],f'{PERSON}/repo');shutil.copy(f'{TICKET}/new-sync-by-hand.zsh',f'{PERSON}/new-sync.zsh');write(f'{PERSON}/sum.txt',digest_of(PROGRAM['new'])+'\n');write(f'{PERSON}/host.txt',ORIGIN+'\n')

def restart():service('bootout');need(lambda:not pids(),90,'b stops');service('bootstrap')

def setup():
 layout();start('a',PROGRAM['old'],A,STORE,f'{W}/a.log')
 time.sleep(30);os.rename(SEALED,ASIDE);service('bootstrap')
 for path,body in (('join.txt',lines()),('known1.txt','known1 one\n'),('known2.txt','known2 one\n'),('known3.txt','known3 one\n')):write(f'{A}/{path}',body)
 need(lambda:text(B,'known3.txt')=='known3 one\n' and text(B,'join.txt')==lines() and text(B,'known1.txt')=='known1 one\n' and text(B,'known2.txt')=='known2 one\n',600,'the base files reach b')
 time.sleep(20);service('bootout');need(lambda:not pids(),90,'b stops')
 for path,body in MINE.items():write(f'{B}/{path}',body)
 service('bootstrap');time.sleep(120)
 row('0','before the start: b runs the old program, only receiving, with the five unsent',f'ground {attest().get("publishGround")}, left: {gone()}',not gone() and attest().get('publishGround')=='unsealed')

def step1():
 code,out=tool('check')
 row('1','check',f"exit {code}, STOP lines: {[l for l in out.splitlines() if l.startswith('STOP')]}",code==0 and 'RESULT: all ok' in out)

def step2():
 global laid
 begun=time.time();code,out=tool('lay','yes\n');laid=begun
 kept=os.path.exists(f'{NATIVE}/repo.before') and digest_of(f'{NATIVE}/repo.before')==TODAY
 runs=digest_of(f'{NATIVE}/repo')==digest_of(PROGRAM['new']) and read(f'{NATIVE}/repo.digest')==digest_of(PROGRAM['new']) and len(pids())==1
 row('2','lay',f'exit {code}, old file kept {kept}, new one runs {runs}, pids {len(pids())}',code==0 and kept and runs)
 write(f'{A}/from-a.txt','from a while b only receives\n');write(f'{A}/join.txt',lines({11:'line 11 changed later on a'}))
 arrived=until(lambda:text(B,'from-a.txt')=='from a while b only receives\n',300);until(lambda:'changed later on a' in text(B,'join.txt'),300);time.sleep(30)
 joined='line 2 changed on b' in text(B,'join.txt') and 'line 11 changed later on a' in text(B,'join.txt')
 row('2','while it only receives: a file of a arrives, the joining one is joined, none of the five leaves',f'arrived {arrived}, joined {joined}, ground {attest().get("publishGround")}, left {gone()}',arrived and joined and not gone())

def step3():
 time.sleep(max(0,laid+140-time.time()));code,out=tool('look');takes,names=listed()
 row('3','look after 2 minutes',f'exit {code}, held {len(names)} {names}, says "so far": {"so far" in out}',code==0 and 'all as it should be so far' in out and names==sorted(MINE))

def step4():
 new=digest_of(PROGRAM['new']);seal_file=f'{STORE}/v1/bootstrap/code/{new}/sealed.json'
 published=until(lambda:os.path.exists(seal_file),1200);measured['published_after']=round(os.path.getmtime(seal_file)-laid) if published else None
 found=until(lambda:logged('holds the seal of this binary',laid),300);measured['seal_found_after']=round(logged('holds the seal of this binary',laid)-laid) if found else None
 sends=until(lambda:attest().get('publishGround')=='ok',300);measured['sends_after']=round(time.time()-laid)
 code,out=tool('look')
 row('4','publishes itself under the program sum, finds its seal, look says it sends',f'published after {measured["published_after"]} s, seal found after {measured["seal_found_after"]} s, ground {attest().get("publishGround")}, look exit {code}',published and found and sends and code==0 and 'RESULT: all as it should be / ' in out)
 write(f'{B}/fresh.txt','written on b after the seal\n');there=until(lambda:text(A,'fresh.txt')=='written on b after the seal\n',600);time.sleep(150)
 row('4','a file written now reaches a, still none of the five',f'fresh arrived {there}, left {gone()}, held {len(listed()[1])}',there and not gone())

def step5():
 os.rename(ASIDE,SEALED);code,out=tool('back','yes\n');off=read(SWITCH) or '';time.sleep(180)
 good=digest_of(f'{NATIVE}/repo')==TODAY and read(f'{NATIVE}/repo.digest')==E13 and '"enabled":false' in off and '"enabled":false' in (read(SWITCH) or '') and len(pids())==1
 row('5','back: sync off, old program runs, none of the five leaves in 3 minutes',f'exit {code}, switch {off}, old runs {good}, left {gone()}',code==0 and good and not gone())
 code,out=tool('look');row('5','look after back',f'exit {code}: {[l for l in out.splitlines() if l.startswith("RESULT")]}',code==0)

def newly_laid():
 """Puts b back to the state after a laying, without the script: new program, its digest, sync on."""
 service('bootout');need(lambda:not pids(),90,'b stops')
 shutil.copy(PROGRAM['new'],f'{NATIVE}/repo.next');os.chmod(f'{NATIVE}/repo.next',0o755);os.replace(f'{NATIVE}/repo.next',f'{NATIVE}/repo');write(f'{NATIVE}/repo.digest',digest_of(PROGRAM['new']))
 if os.path.exists(SWITCH):os.remove(SWITCH)
 service('bootstrap');need(lambda:len(pids())==1,60,'b runs');time.sleep(45)
def switched_off():return '"enabled":false' in (read(SWITCH) or '')
def old_file():return digest_of(f'{NATIVE}/repo')==TODAY

def killed():
 for name,point in (('after the switch is off','bootout:before'),('after the service stopped','bootout:after'),('after the old file is placed','restored'),('before the start','bootstrap:before')):
  newly_laid();write(f'{RUN}/die',point);code,out=tool('back','yes\n');time.sleep(5)
  state=f'exit {code}, switch {"OFF" if switched_off() else "ON"}, program {"old" if old_file() else "new"}, running {len(pids())}, loaded {os.path.exists(RUN+"/loaded")}'
  dangerous=old_file() and not switched_off();fired=not os.path.exists(f'{RUN}/die')
  row('B',f'back killed {name}',state,fired and code<0 and switched_off() and not dangerous)
  code_look,out_look=tool('look');seen=[l.split(' / ')[0] for l in out_look.splitlines() if l.startswith(('STOP','RESULT'))]
  code2,out2=tool('back','yes\n');good=code2==0 and old_file() and read(f'{NATIVE}/repo.digest')==E13 and switched_off() and len(pids())==1
  row('B',f'then look, and back again ({name})',f'look says {seen}; second back exit {code2}, good end {good}, left {gone()}',good and not gone())
 newly_laid();before=pids();os.chmod(f'{B}/.cache/f',0o500)
 try:code,out=tool('back','yes\n');same=pids()==before and not old_file() and read(f'{NATIVE}/repo.digest')==digest_of(PROGRAM['new']) and not os.path.exists(SWITCH)
 finally:os.chmod(f'{B}/.cache/f',0o700)
 row('B','back with a switch that cannot be written',f'exit {code}, nothing else changed (same pid, new file, digest, no switch): {same}',code==3 and same)
 code,out=tool('back','yes\n');row('B','and back once it can be written',f'exit {code}, switch {"OFF" if switched_off() else "ON"}, old {old_file()}',code==0 and switched_off() and old_file())

def step6():
 if os.path.isdir(ASIDE):os.rename(ASIDE,SEALED)
 os.remove(SWITCH);restart();time.sleep(300);first=gone()
 restart();time.sleep(240);then=gone()
 row('6','old program sealed, sync on again: of the five it sends (5 minutes, then after a restart 4 more)',f'{len(first)} of 5, then {len(then)} of 5: {then}; on a: '+', '.join(f'{p}={"b" if (("changed on b" in text(A,p)) if p=="join.txt" else text(A,p)==t) else "not b"}' for p,t in MINE.items()),None)

def step7():
 os.rename(SEALED,ASIDE);restart();time.sleep(30)
 late={'late-new.txt':'late and unsent\n','known3.txt':'known3 changed and unsent\n'}
 before_list=listed();before_sent={p:sent(p) for p in [*MINE,*late]}
 for path,body in late.items():write(f'{B}/{path}',body)
 time.sleep(60);by_old=[p for p in late if sent(p)>before_sent[p]]
 code,out=tool('lay','yes\n');time.sleep(240)
 takes,names=listed();left=[p for p in [*MINE,*late] if sent(p)>before_sent[p] and p not in by_old]
 write(f'{B}/fresh2.txt','written after the second laying\n');there=until(lambda:text(A,'fresh2.txt')=='written after the second laying\n',600)
 row('7','lay a second time: same list plus the new unsent, none of what lies unsent leaves, new work does',f'exit {code}; list takes {before_list[0]} -> {takes}, rows {names}; old had sent of the late two: {by_old}; left after laying: {left}; new work arrived {there}',code==0 and set(before_list[1])<=set(names) and set(late)-set(by_old)<=set(names) and not left and there)
 code,out=tool('look');row('7','look after the second laying',f'exit {code}: {[l for l in out.splitlines() if l.startswith(("STOP","RESULT"))]}',code==0)

def scripted():
 """The boot program answers with the script daemon when the new program is started: lay must go back by itself."""
 newly_old()
 write(f'{RUN}/script-daemon-after-new','')
 code,out=tool('lay','yes\n')
 row('5b','the script daemon starts instead of the program: lay goes back by itself',f'exit {code}, says script daemon {"script daemon started instead" in out}, switch {"OFF" if switched_off() else "ON"}, old file {old_file()}, running {len(pids())}',code==3 and 'script daemon started instead' in out and old_file() and switched_off() and len(pids())==1)
 os.remove(f'{RUN}/script-daemon-after-new')

def newly_old():
 """Sync on again with the old program, its seal away, so that it only receives and nothing leaves."""
 if not os.path.isdir(ASIDE):os.rename(SEALED,ASIDE)
 if os.path.exists(SWITCH):os.remove(SWITCH)
 restart();need(lambda:len(pids())==1,60,'b runs');time.sleep(20)

def sealed():
 """A sealed copy of the new program lies in the store before the laying."""
 setup();new=digest_of(PROGRAM['new']);seal(STORE,'new',new)
 code,out=tool('check');row('S','check with a sealed copy laid beforehand',f'exit {code}, says so: {"sends from the first minute" in out}',code==0 and 'sends from the first minute' in out)
 code,out=tool('lay','yes\n');laid_at=time.time();row('S','lay',f'exit {code}, says it should send at once: {"should send at once" in out}',code==0 and 'should send at once' in out)
 sends=until(lambda:attest().get('publishGround')=='ok',180);measured['sealed_sends_after']=round(time.time()-laid_at)
 write(f'{B}/fresh.txt','written on b right after laying\n');there=until(lambda:text(A,'fresh.txt')=='written on b right after laying\n',300)
 write(f'{A}/from-a.txt','from a\n');write(f'{A}/join.txt',lines({11:'line 11 changed later on a'}));came=until(lambda:text(B,'from-a.txt')=='from a\n' and 'changed later on a' in text(B,'join.txt'),300)
 time.sleep(max(0,laid_at+150-time.time()));code,out=tool('look')
 row('S','sends at once, and none of the five leaves',f'ground ok {sends} after {measured["sealed_sends_after"]} s, fresh file reaches a {there}, a file of a arrives and joins {came}, held {len(listed()[1])}, left {gone()}',sends and there and came and not gone() and len(listed()[1])==5)
 row('S','look after 2 minutes expects sends',f'exit {code}: {[l.split(" / ")[0] for l in out.splitlines() if l.startswith(("STOP","RESULT","daemon:"))]}',code==0 and 'RESULT: all as it should be / ' in out)
 time.sleep(240);row('S','still none of the five after 4 more minutes',f'left {gone()}',not gone())

def release():
 layout();service('bootstrap');time.sleep(90)
 code,out=tool('check');row('A','check with the real holds file and machine.json',f'exit {code}',code==0)
 code,out=tool('lay','yes\n');laid=time.time();new=digest_of(PROGRAM['new'])
 row('A','lay',f'exit {code}',code==0)
 real=f'/Users/Shared/semio-store/v1/native/darwin-aarch64/001797831175781-fb1d489bee6b1ff4'
 record=json.load(open(f'{real}/native.json'));marker=json.load(open(f'{real}/promoted.json'))
 proof=lambda m:hashlib.sha256('\0'.join(['promotion/v1',m['target'],m['sha256'],m['sourceDigest'] or '',m['flight'],str(m['promotedAtMs'])]).encode()).hexdigest()
 row('A','the proof of the real promotion marker is reproduced',str(proof(marker)==marker['proof']),proof(marker)==marker['proof'])
 time.sleep(20);now=int(time.time()*1000);record['publishedAtMs']=now;marker['promotedAtMs']=now;marker['proof']=proof(marker)
 folder=f'{STORE}/v1/native/darwin-aarch64/{now:015d}-{TODAY[:16]}';os.makedirs(folder);shutil.copy(PROGRAM['old'],f'{folder}/repo');write(f'{folder}/native.json',json.dumps(record,separators=(',',':'))+'\n');write(f'{folder}/promoted.json',json.dumps(marker,separators=(',',':'))+'\n')
 same=lambda:digest_of(f'{NATIVE}/repo')==new and read(f'{NATIVE}/repo.digest')==new
 broken=[]
 def watch(seconds):
  begun=time.time()
  while time.time()-begun<seconds:
   if not same() or len(pids())!=1:broken.append((round(time.time()-laid),len(pids()),same()))
   time.sleep(20)
 watch(max(0,laid+200-time.time()));restart();need(lambda:len(pids())==1,60,'b runs');restarted=time.time();pid=pids();print('  restarted',flush=True)
 watch(2580)
 row('A','held (real holds file): release of the old program in the store, dated after the laying',f'watched {round(time.time()-restarted)} s after one restart ({round(restarted-laid)} s after the laying), i.e. release checks at about 2, 7, ... 42 min, three of them past the 30 min dwell; file, digest and one program unchanged: {not broken} {broken[:3]}; same pid {pids()==pid}',not broken and pids()==pid and not logged('of the store is staged',laid))
 holds=json.load(open(f'{B}/{HOLDS}'));holds['holds']['native']['released']=[ORIGIN];released=time.time();write(f'{B}/{HOLDS}',json.dumps(holds))
 did=until(lambda:not same() or logged('Staging the native binary of the store failed',released),900)
 time.sleep(120)
 row('A','control: the same Mac, the holds file releases it',f'within {round(time.time()-released)} s: program {"old release taken" if old_file() else "unchanged"}, digest {(read(NATIVE+"/repo.digest") or "")[:12]}, staged line {bool(logged("of the store is staged",released))}, failed line {bool(logged("Staging the native binary of the store failed",released))}, running {len(pids())}',did)
 code,out=tool('look');row('A','look after the control',f'exit {code}: {[l.split(" / ")[0] for l in out.splitlines() if l.startswith(("STOP","RESULT"))]}',code!=0 if old_file() else None)

try:
 for part in {'release':(release,),'sealed':(sealed,)}.get(PART,(setup,step1,step2,step3,step4,step5,killed,scripted,step6,step7)):
  try:part()
  except Exception as error:
   row(part.__name__,'the part stopped',f'{type(error).__name__}: {error}',False)
   if part in (setup,step2,sealed,release):break
finally:
 if os.path.exists(f'{RUN}/fakectl'):service('bootout')
 if os.path.isdir(ASIDE) and not os.path.isdir(SEALED):os.rename(ASIDE,SEALED)
 end_all();print('left running for b:',pids())
 print('measured:',json.dumps(measured))
 for item in rows:print(' | '.join(item))
 json.dump({'rows':rows,'measured':measured},open(f'{S}/result.json','w'),ensure_ascii=False,indent=1)
 print('TRIAL ENDED',f"{sum(r[3]=='passed' for r in rows)} passed, {sum(r[3]=='FAILED' for r in rows)} failed")
