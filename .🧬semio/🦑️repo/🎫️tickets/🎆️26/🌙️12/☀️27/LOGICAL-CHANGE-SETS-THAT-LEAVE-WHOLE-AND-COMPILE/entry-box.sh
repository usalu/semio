#!/bin/zsh
# lean-builds' sandbox (its profile.sb, unchanged) with a box folder of its own, so that two sessions never end each other's processes.
# TRIAL_BOX=<name> gives a user a box folder of its own; a lock lets one user in at a time; TRIAL_LIMIT=<seconds>, default 900.
# entry-box.sh <command...>: runs a command inside the trial sandbox with an empty environment, a session of its own and a time limit; ends only its own group.
O="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/trial-59-41"; H=$HOME; L=${TRIAL_LIMIT:-900}
exec /usr/bin/python3 -I - "$O" "$H" "$L" "$@" <<'P'
import os,sys,subprocess,signal,time
O,H,L,*C=sys.argv[1:];W=H+'/.local/share/semio/entry-tests-box';N=os.environ.get('TRIAL_BOX','box')
if not N.replace('-','').isalnum():sys.exit('TRIAL_BOX: letters, digits and - only')
B=W+'/'+N;os.makedirs(B,exist_ok=True)
import fcntl
K=open(W+'/user.lock','a+')
try:fcntl.flock(K,fcntl.LOCK_EX|fcntl.LOCK_NB)
except OSError:sys.exit('somebody else uses the sandbox; one user at a time')
if os.path.realpath(B).startswith(os.path.realpath(H+'/Documents')):sys.exit('the box must not lie in the checkout')
env={'HOME':B+'/home','TMPDIR':B+'/tmp','PATH':B+'/bin:/usr/bin:/bin:/usr/sbin:/sbin','LANG':'en_US.UTF-8','SEMIO_LANGUAGE':'en','SEMIO_REPO_SELF_REINSTALL':'off'}
for d in('home','tmp'):os.makedirs(B+'/'+d,exist_ok=True)
D={'BOX':B,'REALFLEET':H+'/Library/Application Support/semio','SSH':H+'/.ssh','KEYCHAINS':H+'/Library/Keychains','LOOPA':'localhost:47910','LOOPB':'localhost:47911','INSTALLEDREPO':H+'/.local/share/semio/repo','LOCALBIN':H+'/.local/bin'}
p=subprocess.Popen(['/usr/bin/sandbox-exec',*[x for k,v in D.items() for x in('-D',k+'='+v)],'-f',O+'/profile.sb',*C],env=env,cwd=B,start_new_session=True)
open(W+'/group.pid','w').write(str(p.pid));print('group',p.pid,'to end it: kill -TERM --',-p.pid,flush=True)
try:r=p.wait(int(L))
except subprocess.TimeoutExpired:print('TIME LIMIT');r=124
for s in(signal.SIGTERM,signal.SIGKILL):
    try:os.killpg(p.pid,s);time.sleep(2)
    except ProcessLookupError:break
    except PermissionError:break
def left():
    t=subprocess.run(['/bin/ps','-axo','pid=,command=','-E'],capture_output=True,text=True).stdout
    return [int(x.split()[0]) for x in t.splitlines() if 'HOME='+B+'/home' in x and int(x.split()[0])!=os.getpid()]
for s in(signal.SIGTERM,signal.SIGKILL):
    for q in left():
        print('left its group, ended:',q,flush=True)
        try:os.kill(q,s)
        except ProcessLookupError:pass
    time.sleep(1)
print('still running from the trial:',left(),flush=True);sys.exit(r)
P
