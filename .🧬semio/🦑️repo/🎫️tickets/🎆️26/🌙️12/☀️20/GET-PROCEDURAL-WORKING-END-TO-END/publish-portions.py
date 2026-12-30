"""🚚️ Hands pending files to the running replica in portions, one portion and at most one compiler pause per loop turn.

At the start of a turn the next portion gets a new modification time (content unchanged, the watcher picks it up) and the history query of `publish-quiet.py` is warmed; our own compilers (`rustc.*3f08/c/`) pause only while the daemon's query runs, at most 13 s. Stops on a pause, breaker or rebaseline line of the replica log.

Usage: python3 -I publish-portions.py <list of repository-relative paths> <portion size> [first index]
@see ./publication-1223.md
"""
import os, re, runpy, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
source = open(os.path.join(HERE, "publish-quiet.py"), encoding="utf-8").read()
tools = {}
exec(source.split("p0=published()")[0], tools)
ROOT, LOG, say = tools["R"], tools["L"], tools["say"]


def log_lines(pattern):
    return subprocess.run(["grep", "-E", pattern, LOG], capture_output=True, text=True).stdout.splitlines()


def published():
    return sum(int(found[1]) for found in (re.search(r"Published (\d+) change", line) for line in log_lines('"event":"published"')) if found)


paths = [line for line in open(sys.argv[1], encoding="utf-8").read().split("\n") if line]
size, at = int(sys.argv[2]), int(sys.argv[3]) if len(sys.argv) > 3 else 0
start, faults, idle = published(), len(log_lines('"event":"blocked"|rebaseline|delete breaker')), 0
deadline = time.time() + 3 * 3600
while time.time() < deadline:
    turn = tools["turns"]()
    while time.time() < deadline and tools["turns"]() == turn:
        time.sleep(1)
    if len(log_lines('"event":"blocked"|rebaseline|delete breaker')) > faults:
        say("FAULT in the replica log, stopping")
        break
    chunk = paths[at:at + size]
    for path in chunk:
        if os.path.isfile(os.path.join(ROOT, path)):
            os.utime(os.path.join(ROOT, path))
    at += len(chunk)
    warm, began = tools["warmer"](), time.time()
    while time.time() - began < 300 and tools["turns"]() <= turn + 1:
        if warm.poll() is not None:
            warm = tools["warmer"]()
        if tools["pid"]():
            seen, ours = time.time(), tools["ours"]()
            tools["send"](ours, tools["signal"].SIGSTOP)
            warm.kill()
            try:
                while tools["pid"]() and time.time() - seen < 13:
                    time.sleep(0.25)
            finally:
                tools["send"](ours, tools["signal"].SIGCONT)
            say("query", round(time.time() - seen, 1), "s, paused", len(ours), "| handed over", at, "of", len(paths), "| published since start", published() - start)
            break
        time.sleep(0.25)
    if warm.poll() is None:
        warm.kill()
    if at >= len(paths):
        idle += 1
        if published() - start >= len(paths) or idle > 6:
            break
say("done: handed over", at, "published since start", published() - start)
