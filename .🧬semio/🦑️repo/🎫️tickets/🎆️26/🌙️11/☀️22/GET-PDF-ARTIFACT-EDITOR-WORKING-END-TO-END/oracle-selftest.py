"""🧪️ Dry run of `batch2-oracle.py`: each check must accept a file pymupdf edited as the editor should and refuse the untouched fixture.

usage: oracle-selftest.py <batch2 fixtures> <work folder> <ttf>
"""
import pathlib, subprocess, sys
import pymupdf

fixtures, work, font = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), sys.argv[3]
oracle = pathlib.Path(__file__).with_name("batch2-oracle.py")


def passes(*args):
    return subprocess.run([sys.executable, "-I", str(oracle), *map(str, args)], capture_output=True).returncode == 0


def edited(name, edit):
    doc = pymupdf.open(fixtures / "tools.pdf")
    edit(doc)
    target = work / f"{name}.pdf"
    doc.save(target)
    return target


def stamp(doc):
    for index, page in enumerate(doc):
        for row, text in enumerate([f"Confidential {index + 1}/4", f"BATES-{100 + index:06d}", f"{index + 1} / 4", "DRAFT"]):
            page.insert_text((72, 300 + 30 * row), text)


def ink(doc):
    note = doc[0].add_ink_annot([[(120, 420), (220, 520), (320, 420), (420, 520)]])
    note.set_colors(stroke=(0.85, 0.1, 0.1))
    note.set_border(width=6)
    note.update()


def embed(doc):
    doc[0].insert_text((72, 400), "quick", fontname="Anta", fontfile=font)


cases = [
    ("highlight", lambda doc: doc[0].add_highlight_annot(pymupdf.Rect(116, 176, 250, 208)), ["highlight", 116, 176, 250, 208]),
    ("ink", ink, ["ink", "0.85,0.1,0.1", 6, 120, 420, 420, 520]),
    ("cropbox", lambda doc: doc[0].set_cropbox(pymupdf.Rect(20, 20, 420, 520)), ["cropbox", 1, 20, 20, 420, 520]),
    ("stamps", stamp, ["stamps", "present"]),
    ("labels", lambda doc: doc.set_page_labels([{"startpage": 0, "prefix": "A-", "style": "", "firstpagenum": 1}]), ["labels", "A-"]),
    ("font", embed, ["font", "Anta", "quick"]),
    ("copies", lambda doc: doc[0].insert_text((200, 600), "quick"), ["copies", "quick", 2]),
]
failed = 0
for name, edit, (command, *args) in cases:
    good = passes(command, edited(name, edit), *args)
    bad = passes(command, fixtures / "tools.pdf", *args)
    failed += not good or bad
    print(f"{name}: accepts edited={good} refuses untouched={not bad}")
print(f"absent on untouched: {passes('stamps', fixtures / 'tools.pdf', 'absent')}")
sys.exit(1 if failed else 0)
