from pathlib import Path
from shutil import copytree
import sys

source = Path(sys.argv[1])
target = Path(sys.argv[2])
for path in source.rglob("*"):
    projected = (target / path.relative_to(source)).resolve()
    if len(str(projected).encode("utf-16-le")) // 2 > 256:
        raise ValueError(f"Staged proof path exceeds 256 characters: {projected}")
copytree(source, target)

style = '''    <style>
      html, body { height: var(--ui-available-height, 100dvh); margin: 0; }
      body { display: grid; grid-template-rows: auto minmax(0, 1fr); }
      #root { height: 100%; min-height: 0; }
      .architect-proof { display: flex; flex-wrap: wrap; align-items: baseline; gap: .25rem .75rem; padding: .3rem .6rem; color: #24292f; background: #fff1c2; font: 600 .82rem/1.35 system-ui, sans-serif; }
      .architect-proof a { color: #174e82; text-decoration: underline; }
      html:lang(de) .architect-proof [lang="en"], html:lang(en) .architect-proof [lang="de"] { display: none; }
    </style>'''
notice = '''    <aside class="architect-proof">
      <span lang="en">Proof of concept</span><a lang="en" href="./?example=demo">Open sample program</a>
      <span lang="de">Machbarkeitsnachweis</span><a lang="de" href="./?example=demo">Beispielprogramm öffnen</a>
    </aside>'''
old_style = '''    <style>
      html, body, #root { height: var(--ui-available-height, 100dvh); margin: 0; }
    </style>'''
for filename in ("index.html", "404.html"):
    path = target / filename
    html = path.read_text(encoding="utf-8")
    root = '    <div class="h-full w-full" id="root"></div>'
    if html.count(root) != 1 or html.count(old_style) != 1:
        raise ValueError(f"{filename} no longer matches the captured proof shell")
    path.write_text(html.replace(old_style, style).replace(root, notice + "\n" + root), encoding="utf-8")
proof = target / "PROOF.md"
with proof.open("a", encoding="utf-8") as notes:
    notes.write("\nThe Pages proof adds the bilingual notice and sample link in the HTML shell; the captured Architect and renderer assets are unchanged. German relationship labels are incomplete in this capture; cross-window catalogue and report actions were not validated.\n")
