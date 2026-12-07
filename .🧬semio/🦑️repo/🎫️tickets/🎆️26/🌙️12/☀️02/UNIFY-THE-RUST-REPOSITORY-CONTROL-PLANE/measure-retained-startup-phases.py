"""🕰️ Measure retained-fixture startup using parent-observed PTY boundaries."""
import argparse, fcntl, hashlib, json, os, pty, select, shutil, struct, subprocess, tempfile, termios, time
from pathlib import Path
import sys

sys.dont_write_bytecode=True
from qualification_source import hold_qualification_source

TICKET = Path(__file__).resolve().parent
ROOT = next(p for p in TICKET.parents if (p / "Cargo.toml").is_file())
GEN = TICKET / "🗑️generated"
FIX = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🧭️journeys"
VECTORS = json.loads((FIX / "🔣️.json").read_bytes())
BINARIES = [GEN / "cs/dashboard-startup-current/semio", GEN / "cs/dashboard-fleet-copy/semio"]

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def terminal():
    fcntl.ioctl(0, termios.TIOCSCTTY, 0)

def trial(binary, language, number, variant):
    with tempfile.TemporaryDirectory(prefix="rt-", dir=GEN) as directory:
        base = Path(directory)
        root, runtime = base / "w", base / "r"
        (root / ".git").mkdir(parents=True)
        runtime.mkdir()
        (root / "📋️project.json").write_bytes((FIX / "🏗️workspace/📋️project.json").read_bytes())
        journal = root / ".🧬semio/🦑️repo/⚡️cache/🎛️dashboard"
        journal.mkdir(parents=True)
        history = VECTORS["retainedSessions"]
        events = []
        for i in range(history["count"]):
            events.append({"type":"session_changed", "session":{"session_id":f"{history['idPrefix']}{i:03}", "command":{"cmd":f"{history['titlePrefix']}{i:03}","args":[],"cwd":str(root),"env":[],"cols":80,"rows":24},"status":"exited","pid":None,"code":0,"started_ms":1000+i,"ended_ms":2000+i}})
        (journal / "events.jsonl").write_text("".join(json.dumps(e, separators=(",", ":")) + "\n" for e in events))
        fleet = VECTORS["fleetNavigation"]
        now = int(time.time() * 1000)
        series = [[now - 300000 + c * 18750,18750,c,c+32,c+15,c+20] for c in range(fleet["seriesColumns"])]
        rows = [{"origin":f"{fleet['originPrefix']}{i:03}","freshness":"live","hostName":"ok","duplicates":0,"cpu":0.65,"memory":0.72,"disk":0.42,"unitsPerMinute":22,"cpuSeries":series,"unitsSeries":series} for i in range(fleet["origins"])]
        saved = root / ".cache/f/dashboard-observations"
        saved.mkdir(parents=True)
        store = root / "unavailable-store"
        (saved / "overview.json").write_text(json.dumps({"version":1,"source":str(store / "v1/origins"),"snapshot":{"atMs":now,"range":"5m","columns":fleet["seriesColumns"],"fromMs":now-300000,"toMs":now,"store":"available","rows":rows}}, separators=(",", ":")))
        env = dict(os.environ, SEMIO_DASHBOARD_RUNTIME_DIR=str(runtime), SEMIO_DASHBOARD_INSTANCE="", SEMIO_DASHBOARD_CONFIG=str(runtime / "p.jsonl"), SEMIO_DASHBOARD_PREFIX="", SEMIO_FLEET_STORE_ROOT=str(store), TERM="xterm-256color", COLORTERM="truecolor", SEMIO_LANGUAGE="en")
        label = VECTORS["localizedForm"]["labels"][language]["newTask"].encode()
        executable = binary
        help_ms = None
        if variant != "retained-inode":
            executable = base / "semio"
            shutil.copyfile(binary, executable)
            executable.chmod(0o755)
        if variant == "help-first":
            before_help = time.monotonic_ns()
            help_output = subprocess.run([executable, "--language", language, "--help"], cwd=root,
                                         env=env, capture_output=True, timeout=8, check=True)
            help_ms = round((time.monotonic_ns()-before_help)/1e6, 3)
            assert help_output.stdout
        data = bytearray()
        master = slave = None
        process = None
        points = {}
        try:
            points["start"] = time.monotonic_ns()
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH",28,220,0,0))
            points["pty"] = time.monotonic_ns()
            process = subprocess.Popen([str(executable),"--language",language],cwd=root,env=env,stdin=slave,stdout=slave,stderr=slave,start_new_session=True,preexec_fn=terminal)
            points["spawn"] = time.monotonic_ns()
            os.close(slave); slave = None
            deadline = time.monotonic() + 8
            while time.monotonic() < deadline:
                if not select.select([master],[],[],deadline-time.monotonic())[0]: break
                data.extend(os.read(master,65536))
                observed = time.monotonic_ns()
                points.setdefault("firstByte", observed)
                if b"\x1b[?1049h" in data: points.setdefault("screen", observed)
                if label in data:
                    points["label"] = observed
                    break
            if "label" not in points or "screen" not in points: raise RuntimeError(f"missing screen or label: {bytes(data[-1000:])!r}")
            os.write(master,b"\x02d")
            until = time.monotonic() + 6
            while True:
                pid, status, usage = os.wait4(process.pid, os.WNOHANG)
                if pid:
                    process.returncode = os.waitstatus_to_exitcode(status)
                    break
                if time.monotonic() >= until:
                    raise TimeoutError("actor did not exit within 6 seconds of terminal detach")
                if select.select([master],[],[],.03)[0]:
                    try:
                        os.read(master,65536)
                    except OSError:
                        time.sleep(.02)
            assert process.returncode == 0
            assert sha(executable) == sha(binary)
            ms = lambda a,b: round((points[a]-points[b])/1e6, 3)
            return {"actor":sha(binary), "locale":language,"sample":number,"variant":variant,"helpMs":help_ms,"ms":{"pty":ms("pty","start"),"spawn":ms("spawn","pty"),"spawnToFirstByte":ms("firstByte","spawn"),"firstByteToScreen":ms("screen","firstByte"),"screenToLabel":ms("label","screen"),"total":ms("label","start")},"rusageThroughTermination":{"userSeconds":usage.ru_utime,"systemSeconds":usage.ru_stime,"voluntarySwitches":usage.ru_nvcsw,"involuntarySwitches":usage.ru_nivcsw},"load":os.getloadavg()[0]}
        finally:
            if process is not None and process.poll() is None:
                process.kill()
                process.wait(timeout=3)
            for fd in (master,slave):
                if fd is not None: os.close(fd)
            subprocess.run([str(binary),"daemon","stop"],cwd=root,env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=10)

def main():
    global FIX, VECTORS
    arguments=argparse.ArgumentParser(description=__doc__)
    arguments.add_argument("binaries",type=Path,nargs="*",default=BINARIES)
    arguments.add_argument("--source",type=Path)
    arguments.add_argument("--output",type=Path,default=GEN/"retained-startup-phase-audit.json")
    arguments.add_argument("--rounds",type=int,default=6)
    arguments.add_argument("--fresh-inodes",action="store_true")
    args=arguments.parse_args()
    binaries=[path.resolve(strict=True) for path in args.binaries]
    if args.source:
        source=args.source.resolve(strict=True)
        seal=json.loads((source/".snapshot.json").read_bytes())["digest"]
        hold_qualification_source(ROOT,seal)
        assert sha(source/".snapshot.rows")==seal
        FIX=source / FIX.relative_to(ROOT)
        VECTORS=json.loads((FIX / "🔣️.json").read_bytes())
    hashes = {str(b):sha(b) for b in binaries}
    variants=["retained-inode","fresh-inode","help-first"] if args.fresh_inodes else ["retained-inode"]
    samples = []
    for i in range(args.rounds):
        actors = binaries if i % 2 == 0 else binaries[::-1]
        for actor in actors:
            locales = ("en","de") if ((i % 4 in (0, 3)) == (binaries.index(actor) == 0)) else ("de","en")
            for locale in locales:
                for variant in variants[i%len(variants):]+variants[:i%len(variants)]:
                    sample = trial(actor,locale,i+1,variant)
                    samples.append(sample)
                    print(json.dumps(sample),flush=True)
    assert hashes == {str(b):sha(b) for b in binaries}
    args.output.write_text(json.dumps({"subjects":hashes,"samples":samples},indent=2)+"\n")

if __name__ == "__main__": main()
