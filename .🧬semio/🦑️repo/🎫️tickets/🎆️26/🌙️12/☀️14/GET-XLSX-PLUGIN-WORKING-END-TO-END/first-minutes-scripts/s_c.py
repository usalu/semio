exec(open("apply.py", encoding="utf-8").read())
p = f"{R}/{I}🎛️control-port/container.tsx"
t = open(p, encoding="utf-8").read()
if "CompactPanelContext" not in t:
    other = open(f"{N}/{I}🎛️control-port/container.tsx", encoding="utf-8").read()
    block = other[other.index("/** 🧰️ Whether a node lies"):other.index("/** 🪢️ A container whose")]
    branch = other[other.index('  if (component.role === "form" && record.layout.kind === "scroll") {'):other.index('  if (component.role === "section"')]
    t = t.replace('import type { MouseEventHandler, ReactNode } from "react";', 'import { createContext, type MouseEventHandler, type ReactNode } from "react";')
    at = t.index("/** 🪢️ A container whose")
    t = t[:at] + block + t[at:]
    at = t.index('  if (component.role === "section"')
    t = t[:at] + branch + t[at:]
    open(p, "w", encoding="utf-8").write(t)
