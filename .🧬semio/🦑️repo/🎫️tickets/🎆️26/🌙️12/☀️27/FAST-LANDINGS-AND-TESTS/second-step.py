#!/usr/bin/env python3
"""🪜️ second-step.py <step 1 stage> <step 2 stage> <sum of step 2> <HH:MM:SS of the would-promote's start> <what step 2 opens>: waits until step 1 is live, then until every machine that receives has it (a machine whose sync is switched off, asked of itself by sync_off.py, does not count), then runs clear-for-landing.sh for step 2. Says what it waits for when that changes. Ends after two hours. Starts nothing else and changes nothing but the hold line, which clear-for-landing.sh takes out as its last step.
@see clear-for-landing.sh"""
import hashlib, importlib.util, json, os, subprocess, sys, time
from importlib.machinery import SourceFileLoader

T = os.path.dirname(os.path.abspath(__file__))
S = os.path.expanduser("~/.local/share/semio/")
L = os.path.expanduser("~/Documents/semio/")
ALL = ["m02", "m03", "m06", "m07", "m08", "m10", "m11", "m14", "m15", "m16", "m17", "m18", "m20", "m21", "m22"]


def load(name):
    loader = SourceFileLoader(name.replace("-", "_"), f"{T}/{name}.py")
    spec = importlib.util.spec_from_loader(loader.name, loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


def say(*words):
    print(time.strftime("%T"), *words, flush=True)


def main(first, second, total, began, opens):
    own, off = load("own-texts"), load("sync_off")
    bases = json.load(open(f"{S}{first}/stage.json", encoding="utf8"))["bases"]
    want = {p: own.sha(f"{S}{first}/tree/{p}") for p in bases}
    end = time.time() + 7200
    while any(own.sha(L + p) != h for p, h in want.items()):
        if time.time() > end:
            say("step 1 did not land within two hours")
            return 1
        time.sleep(3)
    say("step 1 is live:", first)
    time.sleep(45)
    left, last = list(ALL), None
    while left and time.time() < end:
        for m in list(left):
            rows = own.every(m, sorted(want), lambda p: os.path.getsize(L + p), own.ask)
            if rows and all(rows.get(p) == h for p, h in want.items()):
                left.remove(m)
            elif off.off(m) is True:
                say(m, "receives nothing, its sync is switched off: does not count")
                left.remove(m)
        if left != last:
            say("still missing:", " ".join(left) if left else "nobody")
            last = list(left)
        if left:
            time.sleep(75)
    if left:
        say("after two hours still missing:", *left)
        return 1
    return subprocess.run(["/bin/zsh", T + "/clear-for-landing.sh", second, total, began, opens, first]).returncode


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]) if len(sys.argv) == 6 else __doc__)
