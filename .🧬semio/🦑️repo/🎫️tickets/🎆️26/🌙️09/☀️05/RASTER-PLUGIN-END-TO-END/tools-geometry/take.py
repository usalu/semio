import pathlib,hashlib,sys,subprocess,json,collections
t=pathlib.Path('/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END')
S='/private/tmp/claude-501/s/410251243752/scratchpad/'
z=t/'freeze-l2n-2026-12-24.py'
for n in sys.argv[1:]:
    r=subprocess.run(['git','apply',str(t/(n+'.patch'))],cwd='/private/tmp/l2n',capture_output=True)
    print(n,'applied' if r.returncode==0 else 'FAIL '+r.stderr.decode()[:200])
    if r.returncode: continue
    print(subprocess.run([sys.executable,S+'chk.py',str(t),n],cwd='/private/tmp/l2n',capture_output=True,text=True).stdout.split('syntax')[-1].strip()[:200])
    s=z.read_text(encoding='utf-8'); i=s.index('\n]',s.index('PATCHED = [\n'))
    s=s[:i].rstrip(',')+',\n    ("%s.patch", "%s"),'%(n,hashlib.sha256((t/(n+'.patch')).read_bytes()).hexdigest())+s[i:]
    q='"static-site-referenced-assets-on-l2n"'; assert q in s; s=s.replace(q,q+', "%s"'%n,1)
    z.write_text(s,encoding='utf-8')
subprocess.run([sys.executable,str(z),'freeze','l2-overlay-2026-12-24.manifest.json'],cwd=t,capture_output=True,check=True)
print(subprocess.run([sys.executable,str(z),'check'],cwd=t,capture_output=True,text=True).stdout.strip().splitlines()[-1][:200])
m=json.load(open(t/'landing-l2n-2026-12-24.manifest.json',encoding='utf-8')); print(len(m['entries']),dict(collections.Counter(r['action'] for r in m['entries'])))
print(subprocess.run([sys.executable,'-I',S+'whole.py'],cwd=S,capture_output=True,text=True).stdout.strip()[-200:])
