"""🔄️ The way there and back: `a` runs OLD, then NEW, then OLD again on one state, beside `b`, which stays on PEER; OLD, NEW and PEER are binaries named by environment variables."""
bins={k:os.environ[k] for k in('OLD','NEW','PEER')};order=[]
def stop(t):
 p=procs.pop(t);p.send_signal(signal.SIGTERM)
 try:p.wait(25);how='ended by itself'
 except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);p.wait();how='KILLED after 25 s'
 return how
def go(t,k):
 f=f'{S}/bin-{k}';os.path.exists(f) or shutil.copy(bins[k],f)
 procs[t]=subprocess.Popen(['/usr/bin/nice','-n','10',f,'--language=en','replica','run','--worktree',f'{S}/{t}','--store',f'{S}/store'],env=env,cwd=S,stdout=open(f'{S}/{t}.log','a'),stderr=subprocess.STDOUT,start_new_session=True)
def rm(t,p):os.remove(f'{S}/{t}/{p}')
same=lambda p:read(f'{S}/a/{p}')==read(f'{S}/b/{p}')
def round_(n):
 r={}
 put('a',f'{n}/new-a.txt',f'a {n}\n');r['new a to b']=until(lambda:read(f'{S}/b/{n}/new-a.txt')==f'a {n}\n',20)
 put('b',f'{n}/new-b.txt',f'b {n}\n');r['new b to a']=until(lambda:read(f'{S}/a/{n}/new-b.txt')==f'b {n}\n',20)
 put('a','shared.txt',f'by a in {n}\n');r['edit a to b']=until(lambda:read(f'{S}/b/shared.txt')==f'by a in {n}\n',20)
 put('b','shared.txt',f'by b in {n}\n');r['edit b to a']=until(lambda:read(f'{S}/a/shared.txt')==f'by b in {n}\n',20)
 rm('a',f'{n}/new-b.txt');r['delete a to b']=until(lambda:read(f'{S}/b/{n}/new-b.txt') is None,20)
 print(n,json.dumps(r))
digests={'OLD':os.environ['OLD_DIGEST'],'NEW':os.environ['NEW_DIGEST']}
print('sealed',subprocess.run([os.environ['NODE'],f'{os.path.dirname(os.path.abspath(sys.argv[0]))}/created-scratch-seal.mjs',os.environ['ENTRY'],f'{S}/store',bins['OLD'],digests['OLD'],bins['NEW'],digests['NEW']],capture_output=True,text=True))
print('stop a',stop('a'),'| stop b',stop('b'));go('b','PEER');go('a','OLD');time.sleep(3);round_('1-old')
put('a','before-switch.txt','written just before\n')
print('switch to NEW:',stop('a'));put('a','while-down.txt','written while a is down\n');put('b','from-b-while-down.txt','b while a down\n');go('a','NEW');time.sleep(3)
print('caught up',{p:until(lambda p=p:same(p) and read(f'{S}/a/{p}'),20) for p in('before-switch.txt','while-down.txt','from-b-while-down.txt')});round_('2-new')
print('back to OLD:',stop('a'));put('a','while-down-2.txt','again\n');go('a','OLD');time.sleep(3)
print('caught up',{'while-down-2.txt':until(lambda:same('while-down-2.txt'),20)});round_('3-back')
time.sleep(2)
tree=lambda t:{os.path.relpath(os.path.join(d,f),f'{S}/{t}'):read(os.path.join(d,f)) for d,ds,fs in os.walk(f'{S}/{t}') if '/.git' not in d and '/.cache' not in d for f in fs}
x,y=tree('a'),tree('b');print('trees equal',x==y,len(x),'files; differing',[p for p in set(x)|set(y) if x.get(p)!=y.get(p)]);print('deleted stayed deleted',all(f'{n}/new-b.txt' not in x for n in('1-old','2-new','3-back')));print('lost a',lost('a'),'lost b',lost('b'))
