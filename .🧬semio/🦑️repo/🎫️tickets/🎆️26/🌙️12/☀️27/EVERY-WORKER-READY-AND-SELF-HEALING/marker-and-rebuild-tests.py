"""🧪️ Runs one part (`first` or `rest`) of the tests of marker-and-rebuild-CHECK-stage."""
import json,os,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__));os.chdir('/Users/ueli/Documents/semio');run=json.load(open(T+'/marker-and-rebuild-tests.json'))[sys.argv[1]]
if subprocess.run([sys.executable,'-I',T+'/banned-check.py',*run]).returncode: sys.exit(75)
join=subprocess.run([sys.executable,'-I',T+'/join-window-0030.py'],capture_output=True,text=True);print('\n'.join(l for l in join.stdout.split('\n') if 'merge' in l or 'OLD' in l or 'files' in l),join.stderr[-400:],flush=True)
if join.returncode or 'merge 1' in join.stdout: sys.exit(76)
code=subprocess.run([sys.executable,'-I','/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py','marker-and-rebuild-CHECK-stage','nice','-n','15','repo','stage','test',os.path.expanduser('~/.local/share/semio/marker-and-rebuild-CHECK-stage'),'--language','en','--',*run],env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off','SEMIO_LAND_REMOTE':'never','SEMIO_LAND_RUST_REMOTE':'never'}).returncode
print('joined',sys.argv[1],len(run),'files exit',code,flush=True);sys.exit(code)
