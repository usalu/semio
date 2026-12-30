"""🩺️ Puts patch 47 (name what stopped the Flow host) into a site copy's bundled Flow host: `flow-cause.py <site copy>`, then fallback-seal.py."""
import glob, sys

[path] = [p for p in glob.glob(f"{sys.argv[1]}/assets/*.js") if "Flow host is closed" in open(p, encoding="utf-8").read() and "Flow bridge closed" in open(p, encoding="utf-8").read()]
text = open(path, encoding="utf-8").read()
for old, new in [
    ("for(const f of n.sessions.values())f.reject?.(u);n.closed=!0}", 'for(const f of n.sessions.values())f.reject?.(u);n.closed=!0,n.failure=u,console.error("[flow] the Flow host stopped",u,u&&u.stack)}'),
    ('return q(new Error("Flow host is closed"));', 'return q(new Error("Flow host is closed",{cause:n.failure}));'),
]:
    assert text.count(old) == 1, old
    text = text.replace(old, new)
open(path, "w", encoding="utf-8").write(text)
print(path)
