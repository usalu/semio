#!/usr/bin/env python3
"""🎯️ One cargo request in one workspace with per-law coverage: native-one-2026-11-28.py <label> <workspace> <cargo args...>; retries only capacity refusals, treats a warden ceiling cancellation as a verdict, appends counts, failing assertions, per-law coverage and stranded/phase prints to draw-native-tests-2026-11-28.md."""
import glob, os, re, subprocess, sys, time
T = os.path.dirname(os.path.abspath(__file__)); G = os.path.join(T, "🗑️generated")
label, ws, args = sys.argv[1], sys.argv[2], sys.argv[3:]
filters = [a for a in (args[args.index("--") + 1:] if "--" in args else []) if not a.startswith("--")]
def text_of(lab): return "".join(open(f, errors="replace").read() for f in sorted(glob.glob(os.path.join(G, f"g28-{lab}-a*.txt"))))
for r in range(1, 41):
    lab = f"{label}-r{r}"
    if not os.environ.get("REPORT_ONLY"): subprocess.run(["sh", os.path.join(T, "native-green-run-2026-11-28.sh"), lab] + args, env=dict(os.environ, WS=ws), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    text = text_of(lab)
    results = re.findall(r"^test result: (\w+)\. (\d+) passed; (\d+) failed", text, re.M)
    ce = re.search(r"^error\[E\d+\]", text, re.M)
    ceiling = re.search(r"ceiling|final.link", text, re.I) and re.search(r"warden", text, re.I)
    if results or ce or ceiling:
        out = [f"\n## Request {label} ({time.strftime('%F %H:%M')}): `{' '.join(args)[:200]}` in workspace `{ws}`\n", f"log `🗑️generated/g28-{lab}-a*.txt`; passed {sum(int(p) for _, p, _ in results)}, failed {sum(int(f) for _, _, f in results)}\n"]
        started = list(dict.fromkeys(re.findall(r"^test (\S+) \.\.\.", text, re.M)))
        failed = set()
        for b in re.findall(r"^failures:\n((?:    \S+\n)+)", text, re.M): failed.update(l.strip() for l in b.splitlines())
        out += ["| filter | tests matched | verdict |", "| --- | --- | --- |"]
        for f in filters:
            hit = [n for n in started if f in n]
            out.append(f"| `{f[:90]}` | {len(hit)} | " + ("NOT RUN (0 tests matched)" if not hit else ("FAILED: " + ", ".join(n for n in hit if n in failed)[:250] if any(n in failed for n in hit) else "green")) + " |")
        for n in failed:
            m = re.search(r"---- " + re.escape(n) + r" stdout ----\n(.*?)(?=\n---- |\nfailures:)", text, re.S)
            body = m.group(1) if m else ""
            pm = re.search(r"panicked at [^\n]*\n(.*?)(?:\nnote:|\Z)", body, re.S)
            out.append(f"- failing `{n}`: `{(pm.group(1).strip() if pm else body.strip()[-400:])[:900]}`")
        blocks, cur, name = {}, [], None
        for l in text.splitlines():
            m = re.match(r"^test (\S+) \.\.\.(.*)$", l)
            if m:
                if name is not None: blocks[name] = cur
                name, cur = m.group(1), []
                rest = m.group(2).strip()
                if rest in ("ok", "FAILED"): blocks[name] = cur; name = None
                elif rest: cur.append(rest)
                continue
            if l.strip() in ("ok", "FAILED") and name is not None: blocks[name] = cur; name = None; continue
            if name is not None: cur.append(l)
        if name is not None: blocks[name] = cur
        pumped = False
        for f in filters:
            lines = [l for n, b in blocks.items() if f in n for l in b if "[returned-pump" in l or "[work-close]" in l]
            if lines:
                if not pumped: out += ["", "Pump / close lines per law (first 8, then the last, verbatim):"]; pumped = True
                out.append(f"- `{f[:80]}`: {len(lines)} lines")
                out += [f"  - `{l[:600]}`" for l in lines[:8]]
                if len(lines) > 8: out.append(f"  - last: `{lines[-1][:600]}`")
        if not pumped: out += ["", "Pump / close lines: none printed by any named law"]
        pr = list(dict.fromkeys(l for l in text.splitlines() if re.search(r"stranded|STRANDED|phase=|\[stall|\[admission", l)))[:20]
        out += (["", "Verbatim stranded/phase lines:"] + [f"- `{l[:700]}`" for l in pr]) if pr else ["", "Verbatim stranded/phase lines: none printed"]
        if ce and not results: out.append(f"- compile error: `{ce.group(0)}`")
        u = re.findall(r"^\[repo cargo\] units: .*$", text, re.M)
        if u: out.append(f"- `{u[-1][:300]}`")
        open(os.path.join(T, "draw-native-tests-2026-11-28.md"), "a").write("\n".join(out) + "\n")
        open(os.path.join(G, "g28.attempts"), "a").write(f"ONE-DONE {label}\n")
        break
    time.sleep(300)
