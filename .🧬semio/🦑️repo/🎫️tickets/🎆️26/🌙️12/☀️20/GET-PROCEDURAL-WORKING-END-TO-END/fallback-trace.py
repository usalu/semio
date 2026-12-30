"""🧪️ One line per worker crossing of an instrumented-worker log: `fallback-trace.py <log> [from-second]`."""
import re, sys
kinds = {}
for line in open(sys.argv[1]):
    m = re.match(r'([\d.]+) warning \[trace (in|out)\] (.*)', line)
    if not m:
        if re.match(r'[\d.]+ (error|pageerror) ', line): print(line[:230].rstrip())
        continue
    t, way, body = float(m[1]), m[2], m[3]
    if len(sys.argv) > 2 and t < float(sys.argv[2]): continue
    rid = (re.search(r'requestId:"(r\d+)"', body) or [0, "?"])[1]
    if way == "in":
        ev = re.findall(r'events:\[\{kind:"([\w-]+)"', body)
        cp = re.search(r'commandPage:\{cursor:\{[^}]*?seq:(\d+)n,kind:(\d+)', body)
        k = re.search(r'kind:"([\w-]+)"', body)[1]
        req = re.search(r'events:\[\{kind:"completed",payload:\{(.{0,120})', body)
        kinds[rid] = f"{k} {','.join(ev)} {'page seq=%s kind=%s' % (cp[1], cp[2]) if cp else ''} {req[1] if req else ''}"
    else:
        st = re.search(r'status:\{tag:"([\w-]+)"', body)
        ci = re.search(r'commandIngress:\{tag:"([\w-]+)"', body)
        eff = re.findall(r'\{tag:"(invoke-extension|publish-event|cancel[\w-]*|invoke[\w-]*|spawn[\w-]*|request[\w-]*)"', body)
        err = "" if "ok:true" in body else body[:150]
        print(f"{t:8.3f} {rid:>5} {kinds.get(rid, ''):60.200} -> {st[1] if st else ''} {ci[1] if ci and ci[1] != 'idle' else ''} {' '.join(eff)} {err}")
