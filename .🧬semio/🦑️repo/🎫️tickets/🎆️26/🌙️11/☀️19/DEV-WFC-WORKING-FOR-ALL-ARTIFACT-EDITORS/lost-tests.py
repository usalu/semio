"""🔎️ Names every test that ran in an earlier complete run of an editor and is absent from its latest one, so that a green run cannot hide lost tests.
Usage: lost-tests.py [earliest run, e.g. 20261223T06]      reads .cache/f/runs, changes nothing"""
import collections, glob, os, re, sys

earliest = sys.argv[1] if len(sys.argv) > 1 else "20261223T06"
runs = collections.defaultdict(list)
for folder in sorted(glob.glob(".cache/f/runs/2026*/")):
    stamp = os.path.basename(folder[:-1])
    if stamp < earliest:
        continue
    try:
        record, text = open(folder + "run.json").read(), open(folder + "output.log", errors="replace").read()
    except OSError:
        continue
    artifact = re.search(r"wfc/🗿️?artifacts/([^/\"]+)/Cargo\.toml", record)
    if "cargo -- test" in record and artifact:
        tests = dict(re.findall(r"(?m)^test (\S+) \.\.\. (ok|FAILED|ignored)", text))
        if len(tests) > 150:
            runs[artifact.group(1)].append((stamp, tests))
for name, history in runs.items():
    stamp, latest = history[-1]
    print(f"## {name}: latest {stamp}, {len(latest)} tests, {sum(state == 'FAILED' for state in latest.values())} failed")
    known = {test: earlier for earlier, tests in history[:-1] for test in tests}
    for test in sorted(set(known) - set(latest)):
        print("   absent since", known[test][:15], test)
