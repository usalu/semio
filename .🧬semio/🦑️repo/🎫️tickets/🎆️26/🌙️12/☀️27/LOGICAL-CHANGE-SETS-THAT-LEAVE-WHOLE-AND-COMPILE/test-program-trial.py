#!/usr/bin/env python3
"""🧪️ Runs one built Rust test program inside the fence of base-trial.sh, after the fence has been proven (without the proof nothing runs). Home and temporary files lie in the scratch folder.

TRIAL=test-program-trial.py zsh base-trial.sh <test program> <new scratch folder> --cwd=<package folder> [--threads=<n>] [--first=<name>,<name>...] [--only-first] [--skip=<name>,...]
The scratch folder must be the program's own CARGO_TARGET_TMPDIR (<build folder>/tmp, built into the program): the tests write there.
With --first these tests run alone before the rest, each with its own line; then the whole program."""
import os,re,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));src=open(T+'/base-trial.py',encoding='utf8').read();A=sys.argv[:];O=dict(a[2:].split('=',1) for a in A[3:] if a.startswith('--') and '=' in a)
sys.argv=[A[0],A[1],A[2],'--expect=today'];exec(src[:src.index("if not preflight()")])
if not preflight():print('THE FENCE IS NOT PROVEN, nothing ran');sys.exit(3)
P,S=A[1],A[2];os.makedirs(S+'/tmp');os.makedirs(S+'/home');env={k:v for k,v in os.environ.items() if not k.startswith(('SEMIO','CARGO'))};env.update(HOME=S+'/home',TMPDIR=S+'/tmp/',CARGO_MANIFEST_DIR=O['cwd'],RUST_BACKTRACE='0')
def run(args,limit):
 t=time.time()
 try:r=subprocess.run([P,*args,'--test-threads='+O.get('threads','4')],cwd=O['cwd'],env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=limit);return r.returncode,r.stdout.decode('utf8','replace'),time.time()-t
 except subprocess.TimeoutExpired as e:return 'TIME OVER',(e.stdout or b'').decode('utf8','replace'),time.time()-t
bad=0
for name in [n for n in O.get('first','').split(',') if n]:
 code,text,s=run([name],900);m=re.search(r'test result: (\w+)\. (\d+) passed; (\d+) failed',text);ran=m and int(m[2])+int(m[3]);ok=code==0 and ran;bad|=not ok
 print('OK    ' if ok else 'NOT RUN' if code==0 else 'FAILED',name,f'{s:.0f} s',flush=True)
 if not ok:print('\n'.join(l for l in text.splitlines() if l.strip() and not l.startswith(('running','note:','failures:','test ','----')))[:3000],flush=True)
if '--only-first' not in A:
 code,text,s=run([x for n in O.get('skip','').split(',') if n for x in ('--skip',n)],5400);open(S+'/whole.txt','w').write(text);print('WHOLE PROGRAM',code,f'{s:.0f} s',*re.findall(r'test result: .*',text),flush=True);bad|=code!=0
 i=text.find('\nfailures:\n');print(text[i:i+12000] if i>=0 else '' if code==0 else text[-3000:])
sys.exit(1 if bad else 0)
