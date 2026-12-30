"""📚️ Authored two-document page identities and independent PDF order readers."""
import pathlib
import sys

import pymupdf
import pypdf

PAGES = {
    "T1": ("Target one ALPHA", "Target payload copper", (400, 500)),
    "T2": ("Target two BRAVO", "Target payload maple", (420, 520)),
    "T3": ("Target three CHARLIE", "Target payload quartz", (440, 540)),
    "S1": ("Source one DELTA", "Source payload violet", (460, 560)),
    "S2": ("Source two ECHO", "Source payload silver", (480, 580)),
}
STAGES = {"target": ["T1", "T2", "T3"], "source": ["S1", "S2"], "merged": ["T1", "S1", "S2", "T2", "T3"]}


def create(path, identities):
    doc = pymupdf.open()
    for identity in identities:
        marker, payload, (width, height) = PAGES[identity]
        page = doc.new_page(width=width, height=height)
        page.insert_text((40, 70), marker, fontsize=18)
        page.insert_text((40, 110), payload, fontsize=14)
    doc.save(path)
    doc.close()


def check(path, stage):
    expected = STAGES[stage]
    mu, py = pymupdf.open(path), pypdf.PdfReader(path)
    assert len(mu) == len(py.pages) == len(expected), "page count differs"
    for index, identity in enumerate(expected):
        marker, payload, size = PAGES[identity]
        for text in (mu[index].get_text(), py.pages[index].extract_text()):
            assert all((name in text) == (key == identity) and (value in text) == (key == identity) for key, (name, value, _) in PAGES.items()), (stage, index, identity, text)
            assert text.count(marker) == 1 and text.count(payload) == 1, (stage, index, text)
        rect, box = mu[index].mediabox, py.pages[index].mediabox
        assert (round(rect.width, 3), round(rect.height, 3)) == size
        assert (round(float(box.width), 3), round(float(box.height), 3)) == size
    mu.close()
    print("both independent PDF readers agree on " + stage + " page order, text and media boxes")


def fixtures(folder):
    folder.mkdir(parents=True, exist_ok=True)
    for stage in ("target", "source"):
        path = folder / (stage + ".pdf")
        create(path, STAGES[stage])
        check(path, stage)


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "fixture":
        fixtures(pathlib.Path(sys.argv[2]))
    elif len(sys.argv) == 4 and sys.argv[1] == "check":
        check(pathlib.Path(sys.argv[2]), sys.argv[3])
    else:
        raise SystemExit("usage: merge-pages-neutral.py fixture <dir> | check <pdf> target|source|merged")
