"""🏗️ Builds guest C with one rustc at a time: ungranted only while the memory guard is calm and 4.8 GB are available, beside one open capacity request whose grant takes over when it comes.
Records the crate and rustc size of every ended run and stops when the same crate is ended twice."""
import os, re, signal, subprocess, sys, time
from collections import Counter
from pathlib import Path

ROOT = "/Users/ueli/Documents/semio"
HERE = Path(__file__).resolve().parent
E = Path("/private/tmp/claude-501/s/068211072079/scratchpad/evidence-c")
BUILD = ["/bin/bash", str(HERE / "🏗️guest-c.sh"), "build"]
ENV = {**os.environ, "J": "1", "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never"}


def say(text):
    line = f"{time.strftime('%H:%M:%S')} {text}"
    print(line, flush=True)
    with (E / "guest-resume.log").open("a") as file:
        file.write(line + "\n")


def calm():
    try:
        text = subprocess.run(["repo", "capacity", "status"], cwd=ROOT, capture_output=True, text=True, timeout=90).stdout
    except subprocess.TimeoutExpired:
        return False
    found = re.search(r"^Memory guard: (\w+) .*?available (\d+) of", text, re.M)
    return bool(found) and found.group(1) == "calm" and int(found.group(2)) >= 4800


def compiling():
    rows = subprocess.run(["ps", "axo", "rss=,command="], capture_output=True, text=True, errors="replace").stdout.split("\n")
    found = [(int(row.split()[0]) // 1024, re.search(r"--crate-name (\S+)", row).group(1)) for row in rows if "bin/rustc" in row and "--crate-name" in row and row.split()]
    return max(found, default=(0, ""))


def queue():
    wrapped = ["/bin/bash", "-c", 'touch "$0"; while [ -e "$1" ]; do sleep 1; done; shift; exec "$@"', str(E / "granted"), str(E / "ungranted-running"), *BUILD]
    return subprocess.Popen(["repo", "capacity", "run", "--memory=2048", "--cpu=1", "--", *wrapped], cwd=ROOT, env=ENV, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)


def finished():
    status = E / "guest-build.status"
    rows = status.read_text().split("\n") if status.exists() else []
    return rows


def main():
    for name in ("granted", "ungranted-running"):
        (E / name).unlink(missing_ok=True)
    before, ended, request, calm_since = len(finished()), Counter(), queue(), None
    while True:
        if (E / "granted").exists():
            (E / "ungranted-running").unlink(missing_ok=True)
            say("the capacity grant came; building under it")
            request.wait()
            rows = finished()
            say(f"granted build: {rows[-2] if len(rows) > 1 else 'no status'}")
            return 0 if "exit 0 " in rows[-2] else 1
        if not calm():
            calm_since = None
            time.sleep(10)
            continue
        calm_since = calm_since or time.time()
        if ended and time.time() - calm_since < 60:
            time.sleep(10)
            continue
        if request.poll() is not None:
            request = queue()
        (E / "ungranted-running").touch()
        say("start without grant (-j 1): guard calm")
        run = subprocess.Popen(BUILD, cwd=ROOT, env=ENV, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        last, first = (0, ""), False
        while run.poll() is None and not (E / "granted").exists():
            time.sleep(3)
            now = compiling()
            if now[1]:
                if last[1] and now[1] != last[1] and not first:
                    say(f"first crate through ({last[1]})")
                    first = True
                last = (max(now[0], last[0]) if now[1] == last[1] else now[0], now[1])
        if run.poll() is None:
            os.killpg(run.pid, signal.SIGTERM)
            run.wait()
            continue
        (E / "ungranted-running").unlink(missing_ok=True)
        rows = finished()
        status = rows[-2] if len(rows) > before + 1 else ""
        if "exit 0 " in status:
            say(f"guest finished without grant: {status}")
            os.killpg(request.pid, signal.SIGTERM)
            return 0
        if run.returncode in (143, 137, -15, -9) or re.search(r"exit (143|137)", status):
            ended[last[1]] += 1
            say(f"run ended by the guard while compiling {last[1] or '?'} (rustc {last[0]} MB)")
            calm_since = None
            if last[1] and ended[last[1]] >= 2:
                say(f"STOP: {last[1]} was ended twice, peak {last[0]} MB")
                os.killpg(request.pid, signal.SIGTERM)
                return 2
            continue
        say(f"build failed: {status or run.returncode}")
        os.killpg(request.pid, signal.SIGTERM)
        return 1


if __name__ == "__main__":
    sys.exit(main())
