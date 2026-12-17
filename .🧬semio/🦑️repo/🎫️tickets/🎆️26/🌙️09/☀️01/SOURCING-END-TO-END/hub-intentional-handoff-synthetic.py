"""🧪 Exercise deliberate observer interruption only with synthetic owned processes."""
import importlib.util, json, os, signal, socket, subprocess, sys, time
from pathlib import Path
sys.dont_write_bytecode=True
HERE=Path(__file__).resolve().parent
GENERATED=HERE/"🗑️generated"

def wait_for(test,seconds=15):
    until=time.monotonic()+seconds
    while time.monotonic()<until:
        if test():return
        time.sleep(0.03)
    raise TimeoutError("synthetic wait")

def ps(pid,field):
    return subprocess.check_output(["ps","-p",str(pid),"-o",field+"="],text=True).strip()

def alive(pid):
    try:os.kill(pid,0);return True
    except ProcessLookupError:return False

def owner(folder):
    while True:
        (folder/"heartbeat").write_text(str(time.monotonic_ns()))
        time.sleep(0.05)

def observer(folder,name):
    spec=importlib.util.spec_from_file_location("synthetic_actual_hub_observer",HERE/"hub-continuation.py")
    module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    module.GENERATED=folder
    log=folder/"owner.log";pid_marker=folder/"owner.pid";exit_marker=folder/"owner.exit";birth=(folder/"owner.birth").read_text()
    module.configuration=lambda args:(name,log,pid_marker,exit_marker,birth,int(pid_marker.read_text()))
    module.listener_identity=lambda owner_pid:(owner_pid,"synthetic",sys.executable,1,1)
    module.valid_verdict=lambda rows,language,generation:True
    def execute(args,env,custody,timeout,capture=False):
        (folder/(name+".acceptance-started")).write_text("yes")
        if capture:
            return json.dumps({"ok":True,"generationId":"a"*64,"schema":"synthetic","selectedRoots":[],"verifiedSourcingExtensionClaims":[],"missingSourcingExtensionClaims":[],"verifiedModules":[],"authentication":{},"signature":{}}).encode()
        for language in ("en","de"):
            target=Path(env["S_PRESENCE_OUTPUT_DIR"])/("presence-live-"+language)
            target.mkdir(exist_ok=True)
            (target/"collaboration.json").write_text("[]")
        return b""
    module.execute=execute
    os.environ["S_HUB_CONTINUATION_READY_SECONDS"]="30"
    (folder/(name+".observer.pid")).write_text(str(os.getpid()))
    module.run_continuation()

def supervisor(folder):
    (folder/"supervisor.pid").write_text(str(os.getpid()))
    process=subprocess.Popen([sys.executable,__file__,"owner",str(folder)],start_new_session=True)
    (folder/"owner.pid").write_text(str(process.pid))
    (folder/"owner.birth").write_text(ps(process.pid,"lstart"))
    (folder/"owner.log").write_bytes(b"")
    with (folder/"first.out").open("w") as output:
        child=subprocess.Popen(["repo","tools","exec","--light","python","--",__file__,"observer",str(folder),"first"],stdout=output,stderr=subprocess.STDOUT)
        (folder/"launcher.pid").write_text(str(child.pid))
        try:child.wait()
        finally:
            if process.poll() is None:
                os.killpg(process.pid,signal.SIGTERM);process.wait(timeout=5)
            (folder/"supervisor.done").write_text("finished")

def no_listener(port):
    with socket.socket() as client:
        client.settimeout(0.2)
        return client.connect_ex(("127.0.0.1",port))!=0

def run(folder,freeze_observer=False):
    if os.name!="posix" or not hasattr(signal,"SIGSTOP"):raise RuntimeError("POSIX signals required")
    folder.mkdir(mode=0o700)
    with socket.socket() as reserve:
        reserve.bind(("127.0.0.1",0));port=reserve.getsockname()[1]
    parent=subprocess.Popen([sys.executable,__file__,"supervisor",str(folder)],start_new_session=True)
    owner_pid=None;observer_pid=None;stopped=False;observer_stopped=False;successor=None
    try:
        wait_for(lambda:(folder/"hub-continuation-lock").is_dir() and (folder/"heartbeat").exists() and (folder/"first.observer.pid").exists())
        owner_pid=int((folder/"owner.pid").read_text());launcher_pid=int((folder/"launcher.pid").read_text());observer_pid=int((folder/"first.observer.pid").read_text())
        ids={"supervisor":(parent.pid,ps(parent.pid,"lstart"),os.getpgid(parent.pid)),"owner":(owner_pid,ps(owner_pid,"lstart"),os.getpgid(owner_pid)),"launcher":(launcher_pid,ps(launcher_pid,"lstart"),os.getpgid(launcher_pid)),"observer":(observer_pid,ps(observer_pid,"lstart"),os.getpgid(observer_pid))}
        assert ids["supervisor"][2]==parent.pid and ids["owner"][2]==owner_pid and ids["launcher"][2]==parent.pid and ids["observer"][2]==observer_pid
        assert int(ps(observer_pid,"ppid"))==launcher_pid and int(ps(launcher_pid,"ppid"))==parent.pid
        assert (folder/"owner.log").read_bytes()==b"" and no_listener(port) and not (folder/"first.acceptance-started").exists()
        assert ps(parent.pid,"lstart")==ids["supervisor"][1]
        os.kill(parent.pid,signal.SIGSTOP);stopped=True
        wait_for(lambda:ps(parent.pid,"state").startswith("T"))
        before=(folder/"heartbeat").read_text()
        wait_for(lambda:(folder/"heartbeat").read_text()!=before)
        assert ps(observer_pid,"lstart")==ids["observer"][1] and os.getpgid(observer_pid)==observer_pid
        if freeze_observer:
            os.kill(observer_pid,signal.SIGSTOP);observer_stopped=True
            wait_for(lambda:ps(observer_pid,"state").startswith("T"))
            assert ps(observer_pid,"lstart")==ids["observer"][1] and os.getpgid(observer_pid)==observer_pid
        assert (folder/"owner.log").read_bytes()==b"" and no_listener(port) and not (folder/"first.acceptance-started").exists()
        if freeze_observer:
            (folder/"owner.log").write_bytes(b"admin capability in /synthetic/capability\n[dev-local-hub] ready\n")
        os.kill(observer_pid,signal.SIGINT)
        if freeze_observer:
            assert ps(observer_pid,"state").startswith("T")
            os.kill(observer_pid,signal.SIGCONT);observer_stopped=False
        wait_for(lambda:not alive(observer_pid) and not (folder/"hub-continuation-lock").exists())
        assert alive(owner_pid) and ps(owner_pid,"lstart")==ids["owner"][1] and not (folder/"first.acceptance-started").exists()
        messages=[]
        for line in (folder/"first.out").read_text().splitlines():
            try:messages.append(json.loads(line))
            except ValueError:pass
        assert any(row.get("stage")=="refused" and row.get("ok") is False for row in messages if isinstance(row,dict))
        with (folder/"second.out").open("w") as output:
            successor=subprocess.Popen(["repo","tools","exec","--light","python","--",__file__,"observer",str(folder),"second"],start_new_session=True,stdout=output,stderr=subprocess.STDOUT)
            wait_for(lambda:(folder/"hub-continuation-lock").is_dir() and (folder/"second.observer.pid").exists())
            if not freeze_observer:(folder/"owner.log").write_bytes(b"admin capability in /synthetic/capability\n[dev-local-hub] ready\n")
            assert successor.wait(timeout=10)==0
        assert (folder/"second.acceptance-started").exists() and not (folder/"hub-continuation-lock").exists() and alive(owner_pid)
        assert ps(parent.pid,"lstart")==ids["supervisor"][1] and os.getpgid(parent.pid)==parent.pid
        os.kill(parent.pid,signal.SIGCONT);stopped=False
        assert parent.wait(timeout=5)==0
        wait_for(lambda:not alive(owner_pid))
        print(json.dumps({"version":1,"verifiedGroups":True,"observerFrozenBeforeProbe":freeze_observer,"readyAppearedWhileFrozen":freeze_observer,"oldObserverInterrupted":True,"oldRefusalIsGeneric":True,"lockReleased":True,"ownerProgressed":True,"successorSettled":True,"continuedSupervisorKilledOwner":True,"listenerProbePort":port}))
    finally:
        if observer_stopped and observer_pid and alive(observer_pid):os.kill(observer_pid,signal.SIGCONT)
        if stopped and alive(parent.pid):os.kill(parent.pid,signal.SIGCONT)
        if successor and successor.poll() is None:
            os.killpg(successor.pid,signal.SIGTERM)
            try:successor.wait(timeout=3)
            except subprocess.TimeoutExpired:os.killpg(successor.pid,signal.SIGKILL);successor.wait()
        if owner_pid and alive(owner_pid) and os.getpgid(owner_pid)==owner_pid:os.killpg(owner_pid,signal.SIGTERM)
        if parent.poll() is None:
            os.killpg(parent.pid,signal.SIGTERM)
            try:parent.wait(timeout=3)
            except subprocess.TimeoutExpired:os.killpg(parent.pid,signal.SIGKILL);parent.wait()

def crash_controller(folder,queued):
    supervisor_pid=int((folder/"supervisor.pid").read_text())
    observer_pid=int((folder/"first.observer.pid").read_text())
    supervisor_birth=ps(supervisor_pid,"lstart");observer_birth=ps(observer_pid,"lstart")
    assert os.getpgid(supervisor_pid)==supervisor_pid and os.getpgid(observer_pid)==observer_pid
    os.kill(supervisor_pid,signal.SIGSTOP);wait_for(lambda:ps(supervisor_pid,"state").startswith("T"))
    os.kill(observer_pid,signal.SIGSTOP);wait_for(lambda:ps(observer_pid,"state").startswith("T"))
    assert ps(supervisor_pid,"lstart")==supervisor_birth and ps(observer_pid,"lstart")==observer_birth
    assert (folder/"owner.log").read_bytes()==b"" and not (folder/"first.acceptance-started").exists()
    if queued:os.kill(observer_pid,signal.SIGINT)
    (folder/"controller.crashed").write_text("queued" if queued else "stopped")
    os.kill(os.getpid(),signal.SIGKILL)

def crash_test(folder,queued):
    folder.mkdir(mode=0o700)
    parent=subprocess.Popen([sys.executable,__file__,"supervisor",str(folder)],start_new_session=True)
    owner_pid=None;observer_pid=None;controller=None
    try:
        wait_for(lambda:(folder/"hub-continuation-lock").is_dir() and (folder/"heartbeat").exists() and (folder/"first.observer.pid").exists())
        owner_pid=int((folder/"owner.pid").read_text());observer_pid=int((folder/"first.observer.pid").read_text())
        parent_birth=ps(parent.pid,"lstart");observer_birth=ps(observer_pid,"lstart")
        controller=subprocess.Popen([sys.executable,__file__,"crash-controller",str(folder),"queued" if queued else "stopped"],start_new_session=True)
        assert controller.wait(timeout=8)<0 and (folder/"controller.crashed").exists()
        assert ps(parent.pid,"state").startswith("T") and ps(observer_pid,"state").startswith("T")
        assert (folder/"hub-continuation-lock").exists() and alive(owner_pid)
        before=(folder/"heartbeat").read_text();wait_for(lambda:(folder/"heartbeat").read_text()!=before)
        assert ps(observer_pid,"lstart")==observer_birth and os.getpgid(observer_pid)==observer_pid
        if not queued:os.kill(observer_pid,signal.SIGINT)
        os.kill(observer_pid,signal.SIGCONT)
        wait_for(lambda:not alive(observer_pid) and not (folder/"hub-continuation-lock").exists())
        assert ps(parent.pid,"lstart")==parent_birth and os.getpgid(parent.pid)==parent.pid
        os.kill(parent.pid,signal.SIGCONT)
        assert parent.wait(timeout=5)==0
        wait_for(lambda:not alive(owner_pid))
        print(json.dumps({"version":1,"failureAfterQueuedSignal":queued,"bothRemainedStopped":True,"lockRemainedHeld":True,"ownerProgressed":True,"independentRecoveryCompleted":True}))
    finally:
        if observer_pid and alive(observer_pid):os.kill(observer_pid,signal.SIGCONT)
        if parent.poll() is None:os.kill(parent.pid,signal.SIGCONT)
        if owner_pid and alive(owner_pid) and os.getpgid(owner_pid)==owner_pid:os.killpg(owner_pid,signal.SIGTERM)
        if controller and controller.poll() is None:controller.kill();controller.wait()
        if parent.poll() is None:
            os.killpg(parent.pid,signal.SIGTERM)
            try:parent.wait(timeout=3)
            except subprocess.TimeoutExpired:os.killpg(parent.pid,signal.SIGKILL);parent.wait()

if __name__=="__main__":
    if len(sys.argv)==2 and sys.argv[1]=="--test":run(GENERATED/("hub-intentional-synthetic-"+str(os.getpid())))
    elif len(sys.argv)==2 and sys.argv[1]=="--freeze-test":run(GENERATED/("hub-freeze-synthetic-"+str(os.getpid())),True)
    elif len(sys.argv)==2 and sys.argv[1]=="--crash-before-signal":crash_test(GENERATED/("hub-crash-before-"+str(os.getpid())),False)
    elif len(sys.argv)==2 and sys.argv[1]=="--crash-after-signal":crash_test(GENERATED/("hub-crash-after-"+str(os.getpid())),True)
    elif len(sys.argv)==4 and sys.argv[1]=="crash-controller":crash_controller(Path(sys.argv[2]),sys.argv[3]=="queued")
    elif len(sys.argv)==3 and sys.argv[1]=="supervisor":supervisor(Path(sys.argv[2]))
    elif len(sys.argv)==3 and sys.argv[1]=="owner":owner(Path(sys.argv[2]))
    elif len(sys.argv)==4 and sys.argv[1]=="observer":observer(Path(sys.argv[2]),sys.argv[3])
    else:raise SystemExit("synthetic fixture only")
