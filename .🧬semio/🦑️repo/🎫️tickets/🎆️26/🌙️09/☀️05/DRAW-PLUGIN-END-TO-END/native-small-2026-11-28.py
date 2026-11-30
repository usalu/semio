#!/usr/bin/env python3
"""🧩️ One request over small Draw crates: retries only capacity refusals, treats a warden ceiling cancellation as a verdict, appends per-crate counts, failing assertions (verbatim) and any warden peak to draw-native-tests-2026-11-28.md. Usage: native-small-2026-11-28.py <label> <crate-suffix>..."""
import glob, os, re, subprocess, sys, time
T = os.path.dirname(os.path.abspath(__file__)); G = os.path.join(T, "🗑️generated")
label, suffixes = sys.argv[1], sys.argv[2:]
P = "semio-s-artifact-draw-drawing-"
args = ["test", "--no-fail-fast"]
for s in suffixes: args += ["-p", P + s]
def text_of(lab):
    return "".join(open(f, errors="replace").read() for f in sorted(glob.glob(os.path.join(G, f"g28-{lab}-a*.txt"))))
for r in ([int(os.environ["REPORT_ONLY"])] if os.environ.get("REPORT_ONLY") else range(1, 41)):
    lab = f"{label}-r{r}"
    if not os.environ.get("REPORT_ONLY"): subprocess.run(["sh", os.path.join(T, "native-green-run-2026-11-28.sh"), lab] + args, env=dict(os.environ, MEM="2500"), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    text = text_of(lab)
    results = re.findall(r"^test result: (\w+)\. (\d+) passed; (\d+) failed", text, re.M)
    ceiling = re.findall(r"^.*(?:ceiling|cancelled \d+ of its processes).*$", text, re.M | re.I)
    ce = re.search(r"^error\[E\d+\]", text, re.M)
    if results or ce or (ceiling and re.search(r"final.link|ceiling", text, re.I)):
        passed = sum(int(p) for _, p, _ in results); failed = sum(int(f) for _, _, f in results)
        out = [f"\n## Small crates request {label} ({time.strftime('%F %H:%M')}): {', '.join(suffixes)}\n", f"passed {passed}, failed {failed}; log `🗑️generated/g28-{lab}-a*.txt`\n"]
        for n in re.findall(r"^test (\S+) \.\.\. FAILED", text, re.M):
            m = re.search(r"---- " + re.escape(n) + r" stdout ----\n(.*?)(?=\n---- |\nfailures:)", text, re.S)
            body = m.group(1) if m else ""
            pm = re.search(r"panicked at [^\n]*\n(.*?)(?:\nnote:|\Z)", body, re.S)
            out.append(f"- `{n}`: `{(pm.group(1).strip() if pm else body.strip()[-300:])[:700]}`")
        if ce and not results: out.append(f"- compile error: `{ce.group(0)}`")
        for l in list(dict.fromkeys(l for l in text.splitlines() if re.search(r"warden|peak|\[unit-cache\]", l, re.I)))[:8]: out.append(f"- warden/peak: `{l[:300]}`")
        units = re.findall(r"^\[repo cargo\] units: .*$", text, re.M)
        if units: out.append(f"- `{units[-1][:300]}`")
        open(os.path.join(T, "draw-native-tests-2026-11-28.md"), "a").write("\n".join(out) + "\n")
        open(os.path.join(G, "g28.attempts"), "a").write(f"SMALL-DONE {label}\n")
        break
    time.sleep(300)
