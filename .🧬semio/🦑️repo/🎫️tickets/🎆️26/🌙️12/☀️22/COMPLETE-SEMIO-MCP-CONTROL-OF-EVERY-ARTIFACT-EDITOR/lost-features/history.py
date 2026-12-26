#!/usr/bin/env python3
"""🕰️ Lines a file's published history dropped without anybody removing them on purpose: a line some publication (or
live-next) held, that the tree's file lacks, and that no publication removed while building on a text that held it. That
is what a version published without a base, or on an older one, does. Reads the fleet journal cache and its blobs only.

Usage: history.py [--tree .cache/live-tree/view] [--protections] [--json <out>] <list file | --judgments [--plugins]>
"""
import hashlib, json, pathlib, pickle, re, sys, time

TICKET = pathlib.Path(__file__).resolve().parent.parent
REPOSITORY = TICKET.parents[6]
BLOBS = pathlib.Path("/Volumes/semio-store/v1/blobs")
PROTECTION = re.compile(r"MAXIMUM|MAX_|LIMIT|[Mm]aximum|[Ll]imit|[Rr]efus|TooLarge|too large|too many|[Bb]ounded|[Vv]alidat|[Ss]aniti[sz]|[Cc]onfirm|[Pp]ermission|[Dd]eni(ed|es)|[Ff]orbid|[Rr]eject|[Gg]uard|[Rr]ead.?[Oo]nly|try_reserve|checked_(add|mul|sub)|saturating_|clamp\(")
_journal = None


def journal():
    global _journal
    if _journal is None:
        _journal = pickle.load(open(TICKET / "🗑️generated/live-tree/journal.pickle", "rb"))["entries"]
    return _journal


def blob(sha):
    try:
        return (BLOBS / sha[:2] / sha).read_text(errors="replace")
    except OSError:
        return None


def lines_of(text):
    return {line.strip() for line in text.split("\n")}


def meaningful(line):
    return len(line) > 14 and not line.startswith(("//", "use ", "pub use ", "#[", "import ")) and bool(re.search(r"[A-Za-z]{3}", line))


def blind(name, tree):
    """🙈️ {line: who dropped it} for one file, and the number of texts that could not be read."""
    publications = sorted(row for row in journal().get(name, ()) if row[1] == "put")
    path = tree / name
    held_now = lines_of(path.read_text(errors="replace")) if path.is_file() else set()
    texts, unread = {}, 0
    for _, _, sha, base in publications:
        for wanted in (sha, base):
            if wanted and wanted not in texts:
                text = blob(wanted)
                unread += text is None
                texts[wanted] = None if text is None else lines_of(text)
    for label in ("live-next", "final-src"):
        source = REPOSITORY / ".cache/native-mcp" / label / name
        if source.is_file():
            texts[label] = lines_of(source.read_text(errors="replace"))
    removed_knowingly = set()
    for _, _, sha, base in publications:
        if base and texts.get(base) is not None and texts.get(sha) is not None:
            removed_knowingly |= texts[base] - texts[sha]
    ever = set().union(*(held for held in texts.values() if held is not None)) if texts else set()
    lost = {}
    for line in ever - held_now - removed_knowingly:
        if not meaningful(line):
            continue
        last = max((row for row in publications if line in (texts.get(row[2]) or ())), default=None)
        later = [row for row in publications if last is None or row[0] > last[0]]
        dropper = next((row for row in later if texts.get(row[2]) is not None and line not in texts[row[2]]), None)
        if dropper is None:
            continue
        had = "no base" if not dropper[3] else "an older base"
        lost[line] = f"{dropper[0].split('-', 2)[2]} {time.strftime('%d %H:%M', time.localtime(int(dropper[0].split('-')[0]) / 1000))}, {had}"
    return lost, unread


def gone_words(lines, text):
    """🔤️ The names and strings of `lines` that the whole of `text` no longer holds."""
    words = set(re.findall(r"[A-Za-z_]\w{3,}", text))
    gone = {word for line in lines for word in re.findall(r"[A-Za-z_]\w{3,}", line) if word not in words}
    gone |= {f'"{value}"' for line in lines for value in re.findall(r'"([^"\n]{3,60})"', line) if value not in text}
    return sorted(gone)


_areas = {}


def elsewhere(words, name, tree):
    """🧭️ Which of the gone names and strings the rest of the file's plugin (or module) still holds, so they only moved."""
    parts = name.split("/")
    area = "/".join(parts[:3] if parts[0].startswith("✏️s") else parts[:5])
    if area not in _areas:
        while len(_areas) >= 6:
            del _areas[next(iter(_areas))]
        held = set()
        for path in (tree / area).rglob("*"):
            if path.suffix in (".rs", ".ts", ".tsx", ".json", ".toml", ".wit") and path.is_file() and path.stat().st_size <= 2_000_000 and not {"node_modules", "target", "🤖️generated"} & set(path.parts):
                text = path.read_text(errors="replace")
                held |= set(re.findall(r"[A-Za-z_]\w{3,}", text))
                held |= {f'"{value}"' for value in re.findall(r'"([^"\n]{3,60})"', text)}
        _areas[area] = held
    return [word for word in words if word in _areas[area]]


if __name__ == "__main__":
    arguments = sys.argv[1:]
    option = lambda flag, default: arguments[arguments.index(flag) + 1] if flag in arguments else default
    tree = REPOSITORY / option("--tree", ".cache/live-tree/view")
    if "--judgments" in arguments:
        rows = [line.split("\t") for line in (TICKET / "🗑️generated/lost-features/view-judgments.tsv").read_text().split("\n") if line]
        names = [row[4] for row in rows if "--plugins" not in arguments or (not row[0].startswith("keep:") and row[4].startswith("✏️s/🔌️plugins"))]
    else:
        names = [line for line in pathlib.Path(arguments[-1]).read_text().split("\n") if line]
    report, unread_total = {}, 0
    for name in names:
        lost, unread = blind(name, tree)
        unread_total += unread
        if "--protections" in arguments:
            lost = {line: by for line, by in lost.items() if PROTECTION.search(line)}
        if lost:
            text = (tree / name).read_text(errors="replace") if (tree / name).is_file() else ""
            missing = gone_words(lost, text)
            moved = set(elsewhere(missing, name, tree)) if missing else set()
            report[name] = {"lines": lost, "gone": [word for word in missing if word not in moved], "moved": sorted(moved)}
    if "--json" in arguments:
        pathlib.Path(option("--json", "")).write_text(json.dumps(report, ensure_ascii=False, indent=1))
    print(f"{len(names)} files; {len(report)} with lines dropped blind, {sum(1 for entry in report.values() if entry['gone'])} of them lacking a name or string; {unread_total} texts not readable")
    for name, entry in sorted(report.items(), key=lambda row: -len(row[1]["gone"])):
        droppers = sorted(set(entry["lines"].values()))
        print(f"{len(entry['lines']):4} {len(entry['gone']):3} {name.replace('🏅️standards/🔖️1/🪆️subsets/✳️any/', '')[-110:]} | {droppers[0]}{' …' if len(droppers) > 1 else ''} | {' '.join(entry['gone'][:8])}")
