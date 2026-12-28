"""🎯️ The short scan: every source file that a Cargo.toml names (`path` of lib, bin, test, example and bench, and `build`) and that is not on live. Such a gap stops a whole package. Reads only the manifests git knows and those in the journals since, not those of tickets and test data; files below `🤖️generated` are made by the build and are no gap; starts no Cargo.

Usage: python3 -I target-gaps.py ; one line per gap: `<missing file>\t<manifest>`; exit 1 when there are gaps. The full scan is `rust-gaps-on-live.ts`."""
import glob
import json
import os
import re
import subprocess
import sys
import time

ROOT = "/Users/ueli/Documents/semio"
TARGET = re.compile(r"^\[+(lib|bin|test|example|bench)\]+\s*$")


def main():
    os.chdir(ROOT)
    begin = time.time()
    environment = {**os.environ, "GIT_OPTIONAL_LOCKS": "0"}
    names = set(filter(None, subprocess.run(["git", "-c", "core.quotepath=off", "ls-files", "--", "*Cargo.toml"], stdout=subprocess.PIPE, env=environment).stdout.decode().split("\n")))
    for journal in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
        if os.path.getmtime(journal) > time.time() - 3 * 86400:
            for line in open(journal, encoding="utf8", errors="replace"):
                if 'Cargo.toml"' in line:
                    names.add(json.loads(line)["path"])
    seen = 0
    gaps = []
    for name in sorted(names):
        if os.path.basename(name) != "Cargo.toml" or not os.path.isfile(name) or name.startswith(".🧬semio/") or "/🗑️generated/" in name or "/🧫️fixtures/" in name:
            continue
        seen += 1
        table = ""
        for line in open(name, encoding="utf8", errors="replace"):
            if line.startswith("["):
                table = "target" if TARGET.match(line) else "package" if line.strip() == "[package]" else ""
            found = re.match(r'^(path|build)\s*=\s*"([^"]+)"', line)
            if found and (found[1] == "path" and table == "target" or found[1] == "build" and table == "package"):
                file = os.path.normpath(os.path.join(os.path.dirname(name), found[2]))
                if not os.path.exists(file) and "/🤖️generated/" not in file:
                    gaps.append((file, name))
    for file, name in gaps:
        print(f"{file}\t{name}")
    print(f"{seen} manifests, {len(gaps)} gaps, {time.time() - begin:.0f} s", file=sys.stderr)
    return 1 if gaps else 0


if __name__ == "__main__":
    sys.exit(main())
