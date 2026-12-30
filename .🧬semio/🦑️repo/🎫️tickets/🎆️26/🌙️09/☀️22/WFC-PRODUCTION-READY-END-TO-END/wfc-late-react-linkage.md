# Current WFC React entry linkage

The canonical distribution link reached 2,288 modules and found 13 late failures (`20261227T045715601Z-23257-rra5yi`), grouped into four missing files and the missing camera owner export. The earlier 2,087-module green run predates these shared changes.

The locale picker and peer caller matched exactly. Recovered the LanguageSwitch metadata from g1-m10 after g1-m16 confirmed absence, SHA-256 `e5a2ac52673a8132c50ebd02242f9aa657de88e1506c125f62ba2dfc777ee073` (`20261227T045831538Z-30808-1gi704`).

Four peers with matching gizmo callers had the same clip-plane owner as live and all lacked its setter. The gizmo lifecycle already acquires and releases the camera marker. Restored that writer against the existing marker property, preserving other Three.js user data. The focused Three suite reproduced the missing export, then passed all four cases, including custody isolation and release through Three.js serialization (`20261227T045902643Z-33994-155sw7`, `20261227T045923504Z-36101-rso2be`). The remaining input, archive and activity owners are being repaired in parallel. Whole-entry linkage must run again after those changes.

The current complete distribution entry links 2,295 modules with zero missing files or exports (`20261227T052002648Z-63990-klfmfh`). The related [renderer and archive recovery](host-activity-archive-recovery.md), [content export recovery](content-export-recovery.md), and editor-input records document the underlying changes and focused test receipts. This verifies authored source linkage; the canonical browser distribution has yet to package and boot the rendered site.
