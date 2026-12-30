import json,os,subprocess,sys,time
os.chdir('/Users/ueli/Documents/semio');H=os.path.expanduser('~/.local/share/semio/')
D='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/'
N=[a for a in sys.argv[2:]];X={'install-equal-blobs-stage':['--uses-checked'],'native-build-asks-the-hold-stage':['--protected=the hold stage itself, read in full, holds.json untouched']}
time.strptime(sys.argv[1],'%Y-%m-%d %H:%M')
while time.strftime('%Y-%m-%d %H:%M')<sys.argv[1]:time.sleep(5)
if os.path.exists('/private/tmp/claude-501/s/313705498617/scratchpad/window.stop'):print('stopped by hand');sys.exit(9)
run=lambda n,*e:subprocess.run([sys.executable,'-I',D+'apply-stage.py',n,*X.get(n,[]),*e],capture_output=True,text=True)
below={}
for n in N:
    r=run(n);b=json.load(open(H+n+'/stage.json'))['bases']
    if r.returncode:
        import re
        stacked=[p for p in b if p in below]
        if not stacked:print('DRY RUN FAILS',n,(r.stdout+r.stderr)[-600:]);sys.exit(1)
        print('built on an earlier stage of this window, judged when it lands:',n)
    for p in b:below[p]=n
print(time.strftime('%T'),'all dry runs done',flush=True)
for n in N:
    r=run(n,'--write');print((r.stdout.strip().split('\n') or [''])[-1][:200],'|',n,flush=True)
    if r.returncode or 'LIVE True' not in r.stdout:print('STOP at',n,(r.stdout+r.stderr)[-900:]);break
r=subprocess.run([sys.executable,'-I',D+'land-preflight.py'],capture_output=True,text=True);print(r.stdout[-1500:])
