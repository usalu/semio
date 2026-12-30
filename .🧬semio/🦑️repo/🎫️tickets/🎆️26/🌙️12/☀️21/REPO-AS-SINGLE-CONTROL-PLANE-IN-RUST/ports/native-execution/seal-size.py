#!/usr/bin/env python3
"""⚖️ Says what the bytes of a sealed graph consist of: per kind of row, per field, how much of it repeats, and what other layouts would take: python3 -I seal-size.py <assembly .graph>"""
import collections, hashlib, json, re, sys, zlib

ROLL = lambda value: json.dumps(value, ensure_ascii=False, separators=(",", ":"))
size = lambda value: len(ROLL(value).encode())
rows, fields, texts, arrays, objects = (collections.Counter() for _ in range(5))
kept, uses = {}, collections.Counter()
shape = collections.Counter()
biggest = []


def field(path, value):
    """📏️ Adds the bytes of one value to its field, names of projects, targets and groups left out."""
    fields[path] += size(value)
    if isinstance(value, dict) and "fileList" not in value:
        for key, child in value.items():
            named = path in ("project.namedInputs", "project.targets", "project.closureRecipes", "project.closureInputs", "end.nativeClosures") or path.endswith(("configurations", ".env", "nativeClosures.*"))
            fields[path + " (names)"] += len(ROLL(key).encode()) + 2
            field(path + ("." + ("*" if named else key)), child)
    elif isinstance(value, list):
        for child in value:
            kind = "reference" if isinstance(child, dict) and "fileList" in child else type(child).__name__ if not isinstance(child, dict) else "object:" + ",".join(sorted(child))
            shape[path + "[" + kind + "]", "count"] += 1
            shape[path + "[" + kind + "]", "bytes"] += size(child) + 1


def repeat(value):
    """🔁️ Counts every array and text once by its content."""
    if isinstance(value, (list, dict)) and value:
        text = ROLL(value).encode()
        if len(text) > 100 and not (isinstance(value, dict) and "fileList" in value):
            key = hashlib.blake2b(text, digest_size=12).digest()
            kept[key] = len(text)
            uses[key] += 1
            if uses[key] == 1:
                for child in value.values() if isinstance(value, dict) else value:
                    repeat(child)
            return
        for child in value.values() if isinstance(value, dict) else value:
            repeat(child)
    elif isinstance(value, str) and len(value) > 40:
        texts[value] += 1



class Shared:
    """🧮️ What the rows would take when every array and object of at least `least` bytes, and with `texts` every repeated text, stood once in a table and was referred to by number."""

    def __init__(self, least=64, number=9):
        self.least, self.number = least, number
        self.own, self.uses, self.words = {}, collections.Counter(), collections.Counter()

    def node(self, value):
        """🪆️ The digest of a value; its own bytes are kept without those of its parts."""
        if isinstance(value, str):
            self.fresh[value] += 1
            return size(value), None
        if not isinstance(value, (list, dict)) or not value:
            return size(value), None
        before, self.fresh = self.fresh, collections.Counter()
        parts, total, own = [], 2, 2
        for key, child in value.items() if isinstance(value, dict) else ((None, item) for item in value):
            full, digest = self.node(child)
            head = 1 + (size(key) + 1 if key is not None else 0)
            total += head + full
            own += head
            if digest is None:
                own += full if not isinstance(child, str) else 0
            else:
                parts.append(digest)
        mine, self.fresh = self.fresh, before
        digest = hashlib.blake2b(ROLL(value).encode(), digest_size=10).digest()
        if digest not in self.own:
            self.own[digest] = (own, total)
            self.words.update(mine)
            self.uses.update(parts)
        return total, digest

    def row(self, value):
        """➕️ Adds one row."""
        self.fresh = collections.Counter()
        _, digest = self.node(value if isinstance(value, (list, dict)) and value else [value])
        self.uses[digest] += 1

    def bytes(self):
        """⚖️ The rows with shared parts and every text written out, and with a text table on top."""
        structure = sum(own for own, _ in self.own.values()) + sum(count * self.number for digest, count in self.uses.items() if count > 1 and self.own[digest][1] >= self.least)
        plain = sum(size(text) * count for text, count in self.words.items())
        table = sum(min(size(text) * count, size(text) + 1 + 7 * count) for text, count in self.words.items())
        return structure + plain, structure + table


shared, lists = Shared(), Shared()
packed, entries, distinct, together = zlib.compressobj(6), 0, {}, 0
with open(sys.argv[1], "rb") as file:
    for line in file:
        together += len(packed.compress(line))
        kind = re.match(rb'\{"kind":"(\w+)"', line)
        row = json.loads(line)
        name = row["kind"]
        rows[name, "rows"] += 1
        rows[name, "bytes"] += len(line)
        if name == "list":
            entries += len(row["files"])
            for path in row["files"]:
                distinct[path] = size(path) + 1
            lists.row(row["files"])
            continue
        if name == "member":
            field("project", row["project"])
            repeat(row["project"])
            shared.row(row["project"])
            biggest.append((len(line), row["name"], len(row["project"]["targets"])))
        else:
            for key, value in row.items():
                field("end." + key, value)
                shared.row(value)
together += len(packed.flush())
total = sum(count for (name, what), count in rows.items() if what == "bytes")
show = lambda number: f"{number / 1e6:8.2f} MB"
print("total", show(total), "| compressed as one stream", show(together))
for name in ("list", "member", "end"):
    print(f"{name:7}", rows[name, "rows"], "rows", show(rows[name, "bytes"]))
print("list entries", entries, "distinct paths", len(distinct), show(sum(distinct.values())))
print("\nfields of the project and end rows (a field contains the ones below it)")
for path, count in fields.most_common(45):
    print(show(count), path)
print("\nentries of arrays")
for (path, _), count in sorted(((key, value) for key, value in shape.items() if key[1] == "bytes"), key=lambda row: -row[1])[:30]:
    print(show(count), f"{shape[path, 'count']:9}", path)
once, all_ = sum(kept.values()), sum(kept[key] * count for key, count in uses.items())
print("\nrepeated arrays and objects over 100 bytes: outermost uses", show(all_), "each once (nested ones counted again)", show(once), "distinct", len(kept))
print("texts over 40 characters left outside them:", show(sum(size(text) * count for text, count in texts.items())), "once", show(sum(map(size, texts))))
print("largest rows", sorted(biggest, reverse=True)[:12])
sizes = sorted((row[0] for row in biggest), reverse=True)
print("rows: median", sizes[len(sizes) // 2], "largest 100 together", show(sum(sizes[:100])), "largest 1000", show(sum(sizes[:1000])))
print("\nother forms, computed, not built")
for label, counted in (("project and end rows", shared), ("file lists", lists)):
    plain, table = counted.bytes()
    print(f"{label:22} equal parts once {show(plain)} | and texts by number {show(table)}")
print("file lists, paths by number", show(sum(distinct.values()) + entries * 6), "(a number takes about 6 bytes)")
