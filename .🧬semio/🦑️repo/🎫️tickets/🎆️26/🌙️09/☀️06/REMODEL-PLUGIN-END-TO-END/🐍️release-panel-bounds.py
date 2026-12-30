"""📐 Replays only the panel bounds observer scheduling fix on the pinned renderer."""

import sys
from pathlib import Path


source, checkout = map(Path, sys.argv[1:])
path = Path("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🟦️.tsx")
start = "    const sync = () => publishShellChromePanelBox(panelShellRoot, key, anchor, safeAreaBoxFromRect(root.getBoundingClientRect()));"
end = "  }, [anchor, panelShellRoot, size, visible]);"
current = (source / path).read_text()
replacement = current[current.index(start):current.index(end)]
assert replacement.count("window.requestAnimationFrame") == 1
assert replacement.count("window.cancelAnimationFrame") == 1
destination = checkout / path
pinned = destination.read_text()
original = pinned[pinned.index(start):pinned.index(end)]
if replacement != original:
    assert original.count("new ResizeObserver(sync)") == 1
    assert original.count('window.removeEventListener("resize", sync)') == 1
    destination.write_text(pinned.replace(original, replacement))
