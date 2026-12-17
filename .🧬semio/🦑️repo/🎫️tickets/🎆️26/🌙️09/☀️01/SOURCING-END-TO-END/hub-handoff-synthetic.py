"""🧪 Exercise a bounded supervisor-stop handoff with synthetic child processes only."""
import json, os, signal, sqlite3, subprocess, sys, time
from pathlib import Path

HERE=Path(__file__).resolve().parent
GENERATED=HERE/"🗑️generated"

def wait_for(test,seconds=8):
    deadline=time.monotonic()+seconds
    while time.monotonic()<deadline:
        if test(): return
        time.sleep(0.03)
    raise TimeoutError("synthetic wait")

def alive(pid):
    try: os.kill(pid,0); return True
    except ProcessLookupError: return False

def birth(pid):
    return subprocess.check_output(["ps","-p",str(pid),"-o","lstart="],text=True).strip()

def state(pid):
    return subprocess.check_output(["ps","-p",str(pid),"-o","state="],text=True).strip()

def owner(folder):
    path=folder/"owner.heartbeat"
    while True:
        path.write_text(str(time.monotonic_ns()))
        time.sleep(0.05)

def observer(folder,seconds,name):
    lock=folder/"lock"
    lock.mkdir()
    try:
        (folder/(name+".started")).write_text(str(os.getpid()))
        deadline=time.monotonic()+seconds
        while time.monotonic()<deadline:
            time.sleep(0.03)
        (folder/(name+".done")).write_text("finished")
    finally:
        lock.rmdir()

def launcher(folder):
    child=subprocess.Popen([sys.executable,__file__,"observer",str(folder),"2.5","first"],start_new_session=True)
    (folder/"observer.pid").write_text(str(child.pid))
    raise SystemExit(1 if child.wait()==0 else 2)

def supervisor(folder):
    (folder/"supervisor.pid").write_text(str(os.getpid()))
    process=subprocess.Popen([sys.executable,__file__,"owner",str(folder)],start_new_session=True)
    (folder/"owner.pid").write_text(str(process.pid))
    child=subprocess.Popen([sys.executable,__file__,"launcher",str(folder)])
    (folder/"launcher.pid").write_text(str(child.pid))
    try:
        child.wait()
    finally:
        if process.poll() is None:
            os.killpg(process.pid,signal.SIGTERM)
            process.wait(timeout=5)
        (folder/"supervisor.done").write_text("finished")

def run(folder):
    if os.name!="posix" or not hasattr(signal,"SIGSTOP"): raise RuntimeError("POSIX stop/continue required")
    folder.mkdir(mode=0o700)
    parent=subprocess.Popen([sys.executable,__file__,"supervisor",str(folder)],start_new_session=True)
    owner_pid=None
    stopped=False
    try:
        wait_for(lambda:(folder/"first.started").exists() and (folder/"owner.heartbeat").exists())
        owner_pid=int((folder/"owner.pid").read_text())
        launcher_pid=int((folder/"launcher.pid").read_text())
        observer_pid=int((folder/"observer.pid").read_text())
        identity={"supervisor":[parent.pid,birth(parent.pid),os.getpgid(parent.pid)],"owner":[owner_pid,birth(owner_pid),os.getpgid(owner_pid)],"launcher":[launcher_pid,birth(launcher_pid),os.getpgid(launcher_pid)],"observer":[observer_pid,birth(observer_pid),os.getpgid(observer_pid)]}
        assert identity["supervisor"][2]==parent.pid and identity["owner"][2]==owner_pid and identity["launcher"][2]==parent.pid and identity["observer"][2]==observer_pid
        assert len({parent.pid,owner_pid,launcher_pid,observer_pid})==4
        assert birth(parent.pid)==identity["supervisor"][1] and os.getpgid(parent.pid)==parent.pid
        os.kill(parent.pid,signal.SIGSTOP);stopped=True
        wait_for(lambda:state(parent.pid).startswith("T"))
        before=(folder/"owner.heartbeat").read_text()
        wait_for(lambda:(folder/"first.done").exists() and not (folder/"lock").exists())
        wait_for(lambda:(folder/"owner.heartbeat").read_text()!=before)
        assert alive(owner_pid) and birth(owner_pid)==identity["owner"][1] and os.getpgid(owner_pid)==owner_pid
        assert not (folder/"supervisor.done").exists()
        launcher_gone = not alive(launcher_pid)
        successor=subprocess.Popen([sys.executable,__file__,"observer",str(folder),"0.2","second"],start_new_session=True)
        assert successor.wait(timeout=5)==0
        assert (folder/"second.done").exists() and not (folder/"lock").exists() and alive(owner_pid)
        assert birth(parent.pid)==identity["supervisor"][1] and os.getpgid(parent.pid)==parent.pid
        os.kill(parent.pid,signal.SIGCONT);stopped=False
        assert parent.wait(timeout=5)==0
        wait_for(lambda:not alive(owner_pid))
        assert (folder/"supervisor.done").exists()
        with sqlite3.connect(":memory:") as database:
            verdict=database.execute("select ? = ? and ? = ? and ? = ? and ? = ?",(identity["supervisor"][0],identity["supervisor"][2],identity["owner"][0],identity["owner"][2],identity["launcher"][2],identity["supervisor"][0],identity["observer"][0],identity["observer"][2])).fetchone()[0]
            assert verdict == 1
        print(json.dumps({"version":1,"stopIsolated":True,"naturalLockRelease":True,"ownerProgressed":True,"successorCompleted":True,"resumedCleanupKilledOwner":True,"sqliteGroupOracle":bool(verdict),"launcherGoneWhileParentStopped":launcher_gone,"groups":identity}))
    finally:
        if stopped and alive(parent.pid): os.kill(parent.pid,signal.SIGCONT)
        if owner_pid and alive(owner_pid) and os.getpgid(owner_pid)==owner_pid: os.killpg(owner_pid,signal.SIGTERM)
        if parent.poll() is None:
            os.killpg(parent.pid,signal.SIGTERM)
            try: parent.wait(timeout=3)
            except subprocess.TimeoutExpired: os.killpg(parent.pid,signal.SIGKILL);parent.wait()

def runner_test(folder):
    if os.name!="posix" or not hasattr(signal,"SIGHUP"): raise RuntimeError("POSIX signals required")
    folder.mkdir(mode=0o700)
    runner=subprocess.Popen(["repo","tools","exec","--light","python","--",__file__,"supervisor",str(folder)],start_new_session=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    supervisor_pid=None
    owner_pid=None
    stopped=False
    try:
        wait_for(lambda:(folder/"first.started").exists() and (folder/"owner.heartbeat").exists(),15)
        supervisor_pid=int((folder/"supervisor.pid").read_text())
        owner_pid=int((folder/"owner.pid").read_text())
        supervisor_birth=birth(supervisor_pid);owner_birth=birth(owner_pid)
        assert os.getpgid(supervisor_pid)==supervisor_pid and os.getpgid(owner_pid)==owner_pid
        os.kill(supervisor_pid,signal.SIGSTOP);stopped=True
        wait_for(lambda:state(supervisor_pid).startswith("T"))
        wait_for(lambda:(folder/"first.done").exists() and not (folder/"lock").exists())
        before=(folder/"owner.heartbeat").read_text()
        os.kill(runner.pid,signal.SIGHUP)
        runner.wait(timeout=5)
        wait_for(lambda:(folder/"owner.heartbeat").read_text()!=before)
        assert alive(supervisor_pid) and state(supervisor_pid).startswith("T") and birth(supervisor_pid)==supervisor_birth
        assert alive(owner_pid) and birth(owner_pid)==owner_birth
        successor=subprocess.Popen([sys.executable,__file__,"observer",str(folder),"0.2","second"],start_new_session=True)
        assert successor.wait(timeout=5)==0 and (folder/"second.done").exists()
        assert birth(supervisor_pid)==supervisor_birth and os.getpgid(supervisor_pid)==supervisor_pid
        os.kill(supervisor_pid,signal.SIGCONT);stopped=False
        wait_for(lambda:(folder/"supervisor.done").exists())
        wait_for(lambda:not alive(owner_pid))
        print(json.dumps({"version":1,"runnerSighupExit":runner.returncode,"stoppedSupervisorSurvived":True,"ownerProgressed":True,"successorCompleted":True,"resumedCleanupKilledOwner":True}))
    finally:
        if stopped and supervisor_pid and alive(supervisor_pid): os.kill(supervisor_pid,signal.SIGCONT)
        if owner_pid and alive(owner_pid) and os.getpgid(owner_pid)==owner_pid: os.killpg(owner_pid,signal.SIGTERM)
        if runner.poll() is None:
            os.killpg(runner.pid,signal.SIGTERM)
            try:runner.wait(timeout=3)
            except subprocess.TimeoutExpired:os.killpg(runner.pid,signal.SIGKILL);runner.wait()

if __name__=="__main__":
    if len(sys.argv)==2 and sys.argv[1]=="--test": run(GENERATED/("hub-handoff-synthetic-"+str(os.getpid())))
    elif len(sys.argv)==2 and sys.argv[1]=="--runner-test": runner_test(GENERATED/("hub-handoff-runner-"+str(os.getpid())))
    elif len(sys.argv)==3 and sys.argv[1]=="supervisor": supervisor(Path(sys.argv[2]))
    elif len(sys.argv)==3 and sys.argv[1]=="launcher": launcher(Path(sys.argv[2]))
    elif len(sys.argv)==3 and sys.argv[1]=="owner": owner(Path(sys.argv[2]))
    elif len(sys.argv)==5 and sys.argv[1]=="observer": observer(Path(sys.argv[2]),float(sys.argv[3]),sys.argv[4])
    else: raise SystemExit("synthetic fixture only")
