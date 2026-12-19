"""📏️ Reads the page boxes a TeX log shows (\\showbox\\ShipoutBox per page) and prints, for every text line next to a frame, the distance between the frame edge and the line's baseline: padding.py <log> [text-height-limit]."""
import re
import sys

LINE = re.compile(r"^(\.+)\\(hbox|vbox)\((-?[\d.]+)\+(-?[\d.]+)\)x([\d.]+)")
GLUE = re.compile(r"^(\.+)\\(?:glue|kern)(?:\(\\\w+\))? ?(-?[\d.]+)")
LEADERS = re.compile(r"^(\.+)\\cleaders (-?[\d.]+)")
PAGE = re.compile(r"^> \\box\d+=")


def pages(path):
    page, out = None, []
    for raw in open(path, encoding="utf-8", errors="replace"):
        raw = raw.rstrip("\n")
        if PAGE.match(raw):
            if page is not None:
                out.append(page)
            page = []
        elif page is not None:
            if raw.startswith("! ") or raw.startswith("l."):
                out.append(page)
                page = None
            else:
                page.append(raw)
    return out


WORD = re.compile(r"^\.+\\TU/[^ ]+ (.+)$")


def items(lines, depth):
    """The main vertical list of the text area at this depth, each line box with its first word."""
    seq = []
    for raw in lines:
        m = WORD.match(raw)
        if m and seq and seq[-1][0] == "box" and not seq[-1][3]:
            seq[-1] = (*seq[-1][:3], m.group(1)[:24])
            continue
        m = LINE.match(raw)
        if m and len(m.group(1)) == depth:
            seq.append(("box", float(m.group(3)), float(m.group(4)), ""))
            continue
        m = LEADERS.match(raw)
        if m and len(m.group(1)) == depth:
            seq.append(("rule", float(m.group(2)), 0.0, "rule"))
            continue
        m = GLUE.match(raw)
        if m and len(m.group(1)) == depth:
            seq.append(("glue", float(m.group(2)), 0.0, "glue"))
    return seq


def report(seq, limit):
    text = lambda it: it[0] == "box" and 2 < it[1] <= limit
    frame = lambda it: it[0] == "rule" or (it[0] == "box" and not text(it))
    rows = []
    for i, it in enumerate(seq):
        if not text(it):
            continue
        j, gap = i - 1, 0.0
        while j >= 0 and seq[j][0] == "glue":
            gap += seq[j][1]
            j -= 1
        if j < 0:
            rows.append(("page top → baseline", gap + it[1], it[3]))
        elif frame(seq[j]):
            rows.append(("edge → baseline", gap + it[1], it[3]))
        j, gap = i + 1, 0.0
        while j < len(seq) and seq[j][0] == "glue":
            gap += seq[j][1]
            j += 1
        if j < len(seq) and frame(seq[j]):
            rows.append(("baseline → edge", it[2] + gap, it[3]))
    return rows


if __name__ == "__main__":
    limit = float(sys.argv[2]) if len(sys.argv) > 2 else 12.0
    for number, lines in enumerate(pages(sys.argv[1]), start=2):
        depth = 4
        print(f"== page {number}")
        for kind, value, word in report(items(lines, depth), limit):
            print(f"  {kind:22} {value:7.3f}  {word}")
