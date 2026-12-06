"""🕰️ Measure retained-fixture startup using parent-observed PTY boundaries."""
import fcntl, hashlib, json, os, pty, select, signal, struct, subprocess, tempfile, termios, time
from pathlib import Path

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

def trial(binary, language, number):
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
        data = bytearray()
        master = slave = None
        process = None
        points = {}
        try:
            points["start"] = time.monotonic_ns()
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH",28,220,0,0))
            points["pty"] = time.monotonic_ns()
            process = subprocess.Popen([str(binary),"--language",language],cwd=root,env=env,stdin=slave,stdout=slave,stderr=slave,start_new_session=True,preexec_fn=terminal)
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
            os.kill(process.pid, signal.SIGKILL)
            until = time.monotonic() + 3
            while True:
                pid, status, usage = os.wait4(process.pid, os.WNOHANG)
                if pid:
                    process.returncode = os.waitstatus_to_exitcode(status)
                    break
                if time.monotonic() >= until:
                    process.returncode = -signal.SIGKILL
                    raise TimeoutError("actor did not exit within 3 seconds of SIGKILL; no resource receipt")
                time.sleep(.02)
            ms = lambda a,b: round((points[a]-points[b])/1e6, 3)
            return {"actor":sha(binary)[:12], "locale":language,"sample":number,"ms":{"pty":ms("pty","start"),"spawn":ms("spawn","pty"),"spawnToFirstByte":ms("firstByte","spawn"),"firstByteToScreen":ms("screen","firstByte"),"screenToLabel":ms("label","screen"),"total":ms("label","start")},"rusageThroughTermination":{"userSeconds":usage.ru_utime,"systemSeconds":usage.ru_stime,"voluntarySwitches":usage.ru_nvcsw,"involuntarySwitches":usage.ru_nivcsw},"load":os.getloadavg()[0]}
        finally:
            if process is not None and process.poll() is None:
                process.kill(); process.wait()
            for fd in (master,slave):
                if fd is not None: os.close(fd)
            subprocess.run([str(binary),"daemon","stop"],cwd=root,env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=10)

def main():
    hashes = {str(b):sha(b) for b in BINARIES}
    samples = []
    for i in range(6):
        actors = BINARIES if i % 2 == 0 else BINARIES[::-1]
        for actor in actors:
            locales = ("en","de") if ((i % 4 in (0, 3)) == (BINARIES.index(actor) == 0)) else ("de","en")
            for locale in locales:
                sample = trial(actor,locale,i+1)
                samples.append(sample)
                print(json.dumps(sample),flush=True)
    assert hashes == {str(b):sha(b) for b in BINARIES}
    (GEN / "retained-startup-phase-audit.json").write_text(json.dumps({"subjects":hashes,"samples":samples},indent=2)+"\n")

if __name__ == "__main__": main()
