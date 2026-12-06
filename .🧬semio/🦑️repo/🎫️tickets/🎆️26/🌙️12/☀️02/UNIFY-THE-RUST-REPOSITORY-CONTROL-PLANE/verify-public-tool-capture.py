"""📥 Compare the frozen registered capture routes against real Git under a private cwd."""
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

root, scratch, retained, *targets = map(Path, sys.argv[1:])
env = dict(os.environ, SEMIO_REPO_PROFILE="1")
for key in ("SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID", "SEMIO_SCRIPT_PROCESS_INVOCATION", "SEMIO_BUILD_MODE"):
    env.pop(key, None)

with tempfile.TemporaryDirectory(prefix="tool-capture-", dir=scratch) as fresh:
    cwd = Path(fresh)
    prefix = ["--repo", str(root)]
    version = subprocess.check_output([retained, *prefix, "--lang=en", "tools", "exec", "--light", "git", "--", "--version"], env=env, text=True).strip()
    def args(actor, language, tool, tail, *flags):
        return [actor, *prefix, "--lang="+language, "tools", "exec", "--capture-tool-v1", "--cwd="+fresh, *flags, tool, "--", *tail]
    def invoke(actor, language, tool, tail, *flags):
        start = time.monotonic()
        result = subprocess.run(args(actor, language, tool, tail, *flags), env=env, capture_output=True, timeout=12)
        return result, round((time.monotonic()-start)*1000, 2)

    literal = ["-n", "", "mit Leerzeichen", "Köln"]
    body = 'alias.verify=!capture() { printf "%s\\n" "$@"; printf "diagnostic\\n" >&2; exit 7; }; capture'
    proof = ["-c", body, "verify", *literal]
    timings = []
    for language, probe in [("en", "--expect-tool-probe"), ("de", "--expect-tool-probe-line")]:
        ref, baseline = invoke(retained, language, "git", proof, probe+"="+version)
        oracle = {"version":1,"status":7,"signal":None,"stdout":"".join(word+"\n" for word in literal),"stderr":"diagnostic\n"}
        assert ref.returncode == 0 and json.loads(ref.stdout) == oracle and b"boot.loaded" in ref.stderr, ref
        tar_ref, tar_ms = invoke(retained, language, "tar", ["--version"])
        assert tar_ref.returncode == 0 and json.loads(tar_ref.stdout)["status"] == 0 and b"boot.loaded" in tar_ref.stderr, tar_ref
        for actor in targets:
            tar_now, native_tar = invoke(actor, language, "tar", ["--version"])
            assert tar_now.returncode == 0 and tar_now.stdout == tar_ref.stdout, tar_now
            assert b"tools.exec.native-capture" in tar_now.stderr and b"boot.loaded" not in tar_now.stderr, tar_now
            timings.append({"language":language,"tool":"tar","retainedMs":tar_ms,"nativeMs":native_tar})
            now, after = invoke(actor, language, "git", proof, probe+"="+version)
            assert now.returncode == 0 and now.stdout == ref.stdout, now
            assert b"tools.exec.native-capture" in now.stderr and b"boot.loaded" not in now.stderr, now
            timings.append({"language":language,"tool":"git","retainedMs":baseline,"nativeMs":after})
    for actor in targets:
        marker = cwd / "unlaunched"
        refused, _ = invoke(actor, "de", "git", ["-c", 'alias.mark=!printf x > "$1"', "mark", str(marker)], "--expect-tool-probe=changed")
        assert refused.returncode == 1 and not refused.stdout and not marker.exists() and b"fehlgeschlagen (probe)" in refused.stderr, refused
        declined, _ = invoke(actor, "en", "tar", ["--version"], "--light")
        assert declined.returncode == 1 and not declined.stdout and b"tools.exec.native-capture" not in declined.stderr, declined
        for stream in ("1", "2"):
            ready = cwd / "started"
            overflow = ("alias.overflow=!run() { printf ready > \"$1\"; while :; do printf %4096s x >&"+stream+"; done; }; run")
            exceeded, _ = invoke(actor, "en", "git", ["-c", overflow, "overflow", str(ready)])
            assert ready.exists() and exceeded.returncode == 1 and not exceeded.stdout and b"262144" in exceeded.stderr, exceeded
            ready.unlink()
        if os.name == "posix":
            ready = cwd / "pid"
            command = ["-c", 'alias.wait=!run() { echo "$$" > "$1"; while :; do sleep 1; done; }; run', "wait", str(ready)]
            child = subprocess.Popen(args(actor, "de", "git", command), env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            try:
                until = time.monotonic()+8
                while not ready.exists() and child.poll() is None and time.monotonic() < until:
                    time.sleep(.025)
                assert ready.exists(), child.poll()
                time.sleep(1.05)
                start = time.monotonic()
                child.send_signal(signal.SIGINT)
                stdout, stderr = child.communicate(timeout=6)
                assert child.returncode == 130 and not stdout and b"tools.exec.native-capture" in stderr and "läuft" in stderr.decode(), (stdout, stderr)
                elapsed = round((time.monotonic()-start)*1000,2)
                pid = int(ready.read_text())
                until = time.monotonic()+3
                while True:
                    try:
                        os.kill(pid, 0)
                    except ProcessLookupError:
                        break
                    assert time.monotonic() < until, f"capture left tool child {pid}"
                    time.sleep(.025)
                timings.append({"signalToExitMs":elapsed,"childReaped":True})
            finally:
                if child.poll() is None:
                    child.kill()
                    child.wait()
    print(json.dumps({"retained":str(retained),"actors":[(str(p),hashlib.sha256(p.read_bytes()).hexdigest()) for p in targets],"timings":timings},ensure_ascii=False))
