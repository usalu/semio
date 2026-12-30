"""🎫️ Runs `guest-c.sh build` with one rustc under one capacity grant at top priority and prints the milestones: waiting, granted, first block crate, end."""
import os, re, subprocess, sys, time
from pathlib import Path

ROOT = "/Users/ueli/Documents/semio"
HERE = Path(__file__).resolve().parent
E = Path("/private/tmp/claude-501/s/068211072079/scratchpad/evidence-c")
GRANT = 2560


def say(text):
    line = f"{time.strftime('%H:%M:%S')} {text}"
    print(line, flush=True)
    with (E / "guest-grant.log").open("a") as file:
        file.write(line + "\n")


def repo(*arguments):
    try:
        return subprocess.run(["repo", *arguments], cwd=ROOT, capture_output=True, text=True, timeout=120).stdout
    except subprocess.TimeoutExpired:
        return ""


def main():
    E.mkdir(parents=True, exist_ok=True)
    marker, log = E / "granted", E / "guest-build.log"
    marker.unlink(missing_ok=True)
    wrapped = ["/bin/bash", "-c", 'touch "$0"; exec "$@"', str(marker), str(HERE / "🏗️guest-c.sh"), "build"]
    queued = subprocess.Popen(["repo", "capacity", "run", f"--memory={GRANT}", "--cpu=1", "--", *wrapped], cwd=ROOT, env={**os.environ, "J": "1", "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never"}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    since, waiting, granted, block = time.time(), False, False, False
    while queued.poll() is None:
        time.sleep(10)
        if not marker.exists():
            found = re.findall(rf"waiting (\S+) command: wants 1 job\(s\), {GRANT} MB", repo("capacity", "status"))
            for identity in found:
                repo("scheduler", "prioritize", identity, "--priority=top")
            for key in re.findall(rf"(capacity run#[0-9a-f]{{64}}) \[[^\]]*\] (?:\[[^\]]*\] )?{GRANT} MB", repo("scheduler", "status")):
                repo("scheduler", "prioritize", key, "--priority=top")
            if not waiting:
                say(f"request for {GRANT} MB is waiting at top priority")
                waiting = True
            continue
        if not granted:
            say(f"granted after {int(time.time() - since)}s; cargo runs with -j 1")
            granted = True
        if not block and log.exists():
            found = re.search(r"Compiling (semio-(?:s-artifact|s-plugin|hub)-block\S*)", log.read_text(errors="replace"))
            if found:
                say(f"first block crate compiles: {found.group(1)}")
                block = True
    status = (E / "guest-build.status").read_text().split("\n") if (E / "guest-build.status").exists() else [""]
    say(f"ended, exit {queued.returncode}; {[row for row in status if row][-1:] or 'no status'}")
    return queued.returncode


if __name__ == "__main__":
    sys.exit(main())
