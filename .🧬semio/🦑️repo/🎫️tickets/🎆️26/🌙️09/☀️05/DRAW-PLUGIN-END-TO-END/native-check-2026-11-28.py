#!/usr/bin/env python3
"""🔎️ One `check --tests --keep-going` round over the changed Draw crates; retries only refusals and SIGTERM, then appends the round (clean or every error with location) to draw-native-tests-2026-11-28.md. Usage: native-check-2026-11-28.py <round>."""
import glob, os, re, subprocess, sys, time
T = os.path.dirname(os.path.abspath(__file__))
G = os.path.join(T, "🗑️generated")
P = "semio-s-artifact-draw-drawing-"
CRATES = ["editor-io-commands", "editor", "editor-tests", "editor-tests-2", "editor-commands", "editor-commands-tests", "editor-tool", "write", "host-tests", "mutations", "viewer"]
args = ["check", "--tests", "--keep-going"]
for c in CRATES: args += ["-p", P + c]

def unit_stats(text):
    import collections
    kinds = collections.Counter(re.findall(r"unit:[a-z][a-z-]*", text))
    out = ["", "Unit cache: " + (", ".join(f"`{k}` x{v}" for k, v in sorted(kinds.items())) if kinds else "no `unit:*` lines in the log")]
    for l in re.findall(r"^\[repo cargo\] units: .*$", text, re.M)[-1:]:
        out.append("Summary: `" + l[:300] + "`")
    refused = [l[:300] for l in text.splitlines() if "host store refused" in l]
    out.append(f"Host store refused: {len(refused)}" + ("".join(f"\n- `{l}`" for l in refused[:5])))
    return out

rnd = sys.argv[1]
for r in range(1, 41):
    lab = f"chk{rnd}-r{r}"
    env = dict(os.environ, MEM="3000")
    subprocess.run(["sh", os.path.join(T, "native-green-run-2026-11-28.sh"), lab] + args, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    text = ""
    for f in sorted(glob.glob(os.path.join(G, f"g28-{lab}-a*.txt")), key=lambda x: int(x.rsplit("-a", 1)[1].split(".")[0]))[-1:]: text += open(f, errors="replace").read()
    errs = re.findall(r"^(error(?:\[E\d+\])?: .*)\n\s*--> (.*)$", text, re.M)
    errs = [e for e in errs if not e[0].startswith("error: could not compile") and "aborting due" not in e[0]]
    compile_fail = re.findall(r"^error: could not compile `([^`]+)`", text, re.M)
    finished = re.search(r"^\s*Finished ", text, re.M)
    if finished and not compile_fail or errs or compile_fail:
        lines = [f"\n## Check round {rnd} ({time.strftime('%Y-%m-%d %H:%M')})\n", f"Log: `🗑️generated/g28-{lab}-a*.txt`\n"]
        if finished and not compile_fail: lines.append("Result: clean.")
        else:
            lines.append("Result: errors.\n")
            for m, loc in errs[:60]: lines.append(f"- `{m[:300]}` at `{loc[:300]}`")
            for c in sorted(set(compile_fail)): lines.append(f"- could not compile `{c}`")
        lines += unit_stats(text)
        open(os.path.join(T, "draw-native-tests-2026-11-28.md"), "a").write("\n".join(lines) + "\n")
        open(os.path.join(G, "g28.attempts"), "a").write(f"CHECK-DONE {rnd}\n")
        break
    time.sleep(300)
