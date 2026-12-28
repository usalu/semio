"""🧫️ Whether a sealed, a published and an approved binary spread to a daemon that has the hold file: `a` and `b` run OLD as installed programs of scratch entries; run only inside the sandbox of `spread.sh`."""
M='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/🔣️holds.json';R='/Users/ueli/Documents/semio'
bins={k:os.environ[k] for k in('OLD','NEW')};D={k:os.environ[k+'_DIGEST'] for k in('OLD','NEW')};N=f'{S}/store/v1/native/darwin-aarch64'
sha256=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest();ids={k:sha256(v) for k,v in bins.items()}
for p in list(procs.values()):
 p.send_signal(signal.SIGTERM);p.wait(25)
procs.clear();shutil.rmtree(f'{N}/x')
js=lambda code:subprocess.run([os.environ['NODE'],'--input-type=module','-e',f'import{{pathToFileURL}}from"node:url";const m=await import(pathToFileURL({json.dumps(os.environ["ENTRY"])}).href),S={json.dumps(S+"/store")};{code}'],capture_output=True,text=True)
def say(*a):print(time.strftime('%H:%M:%S'),*a,flush=True)
def go(t):
 e=f'{S}/entry-{t}';os.makedirs(f'{e}/native',exist_ok=True)
 if not os.path.exists(f'{e}/native/repo'):shutil.copy(bins['OLD'],f'{e}/native/repo');open(f'{e}/native/repo.digest','w').write(D['OLD'])
 os.makedirs(os.path.dirname(f'{S}/{t}/{M}'),exist_ok=True);shutil.copy(f'{R}/{M}',f'{S}/{t}/{M}')
 procs[t]=subprocess.Popen([f'{e}/native/repo','--language=en','replica','run','--worktree',f'{S}/{t}','--store',f'{S}/store'],env={**env,'SEMIO_FLEET_ENTRY_DIR':e,'SEMIO_FLEET_SIDECARS':'off'},cwd=S,stdout=open(f'{S}/{t}.log','a'),stderr=subprocess.STDOUT,start_new_session=True)
installed=lambda t:{v:k for k,v in ids.items()}.get(sha256(f'{S}/entry-{t}/native/repo'),'other')
promoted=lambda k:[json.load(open(f'{N}/{d}/promoted.json'))['flight'] for d in os.listdir(N) if d.endswith(ids[k][:16]) and os.path.exists(f'{N}/{d}/promoted.json')]
say('sealed OLD and NEW',subprocess.run([os.environ['NODE'],f'{os.path.dirname(os.path.abspath(sys.argv[0]))}/created-scratch-seal.mjs',os.environ['ENTRY'],f'{S}/store',bins['OLD'],D['OLD'],bins['NEW'],D['NEW']],capture_output=True,text=True).stdout.split())
say('OLD published, not approved',js(f'console.log(m.publishNativeV1(S,{json.dumps(bins["OLD"])},{{target:"darwin-aarch64",sourceDigest:"{D["OLD"]}",publisher:"g1-server",nowMs:Date.now()-1200000}}))').stdout.strip())
go('a');go('b');t0=time.time();state=None;phase='only sealed';asked=None
while time.time()-t0<3600:
 for t in 'ab':
  if procs[t].poll() is not None:say(t,'ended with',procs[t].returncode,'and starts again');go(t)
 now=(installed('a'),installed('b'),promoted('OLD'),promoted('NEW'))
 if now!=state:say(phase,'| installed a, b:',now[0],now[1],'| approved OLD:',now[2],'NEW:',now[3]);state=now
 if phase=='only sealed' and time.time()-t0>2280:
  say('after 38 min: NEW only sealed, still installed:',now[0],now[1]);js(f'm.publishNativeV1(S,{json.dumps(bins["NEW"])},{{target:"darwin-aarch64",sourceDigest:"{D["NEW"]}",publisher:"g1-server",nowMs:Date.now()-660000}})');phase='NEW published'
  asked=time.time()
 if phase=='NEW published' and time.time()-asked>420:
  say('after 7 min: NEW published, not approved, installed:',now[0],now[1]);say(js(f'console.log(JSON.stringify(m.promoteNativeV1(S,{{target:"darwin-aarch64",sha256:"{ids["NEW"]}",flight:"scratch"}})))').stdout.strip());phase='NEW approved';asked=time.time()
 if phase=='NEW approved' and (now[:2]==('NEW','NEW') or time.time()-asked>780):say('end: installed',now[0],now[1]);break
 time.sleep(5)
for t in 'ab':say(t,{l.split('"en":"')[1][:150] for l in open(f'{S}/{t}.log',errors='replace') if '"en":"' in l and ('native' in l or 'sealed' in l)})
