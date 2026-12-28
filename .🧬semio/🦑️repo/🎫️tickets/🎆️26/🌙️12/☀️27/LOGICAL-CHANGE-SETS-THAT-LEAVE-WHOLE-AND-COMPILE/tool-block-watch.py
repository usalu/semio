"""🧯️ Watches live for tool blocks and fetches the missing file by itself: when the tool check names an imported file that is not there, it calls `fetch-batch.py`, which holds all the rules, checks again and goes on watching; it stops only when the tools stay blocked, so that somebody looks.

usage: python3 -I tool-block-watch.py [--every 120] [--minutes 600] [--dry]

It fetches only sources and data below the framework folder, never rules, holds or anything native, at most four rounds for one block. Every other finding (a missing export, a parse error) is only reported.
"""
import glob
import os
import re
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
CHECK = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🧰️tool-check/📜️script.ts"
FINDING = re.compile(r"^missing-target (.+?):\d+ -> (.+?) \[[^\]]*\]\n\s+(\.\S+)", re.M)
NEVER = ("AGENTS.md", "CLAUDE.md", "✋️holds", "📥️installation/🏛️native", "/.git/")


def number(name, fallback):
    return float(sys.argv[sys.argv.index(name) + 1]) if name in sys.argv else fallback


def check():
    bun = glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun"))[0]
    try:
        done = subprocess.run(["nice", "-n", "15", bun, CHECK, "--root", ROOT, "--language=en", "--live"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=170)
    except subprocess.TimeoutExpired:
        return None, "the check took longer than 170 s"
    return done.returncode, done.stdout.decode("utf8", "replace").strip()


def allowed(path):
    return path.startswith("🧰️framework/") and path.endswith((".ts", ".tsx", ".mts", ".mjs", ".json")) and not any(part in path for part in NEVER)


def main():
    os.chdir(ROOT)
    started = time.time()
    print(time.strftime("%H:%M:%S"), "watching for tool blocks", flush=True)
    while time.time() - started < number("--minutes", 600) * 60:
        code, text = check()
        if code in (0, None):
            time.sleep(number("--every", 120))
            continue
        time.sleep(20)
        code, text = check()
        if code in (0, None):
            continue
        print(time.strftime("%H:%M:%S"), "TOOLS BLOCKED\n" + text[:1500], flush=True)
        for _ in range(4):
            wanted = {}
            for importer, target, specifier in FINDING.findall(text):
                if allowed(target) and not os.path.exists(target):
                    wanted.setdefault(importer, []).append(specifier)
            if not wanted or "--dry" in sys.argv:
                print("nothing to fetch" if not wanted else f"would fetch {wanted}")
                break
            pairs = [f"{importer}={specifier}" for importer, specifiers in wanted.items() for specifier in dict.fromkeys(specifiers)]
            done = subprocess.run(["python3", "-I", os.path.join(HERE, "fetch-batch.py"), *pairs], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            print(done.stdout.decode("utf8", "replace").strip()[:3000], "| exit", done.returncode, flush=True)
            stopped = done.returncode != 0
            code, text = check()
            print(time.strftime("%H:%M:%S"), "check again:", text.split("\n")[-1][:200], flush=True)
            if code == 0 or stopped:
                break
        if code != 0:
            return 1
    return 0


sys.exit(main())
