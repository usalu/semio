"""Compare the implementation registry to the public Excel worksheet-function index."""
from collections import defaultdict
from html.parser import HTMLParser
from pathlib import Path
import json
import re
import sys


class WorksheetIndex(HTMLParser):
    def __init__(self):
        super().__init__()
        self.row = None
        self.cell = None
        self.rows = []

    def handle_starttag(self, tag, _attributes):
        if tag == "tr":
            self.row = []
        elif tag == "td" and self.row is not None:
            self.cell = []

    def handle_endtag(self, tag):
        if tag == "td" and self.cell is not None:
            self.row.append(" ".join(self.cell).strip())
            self.cell = None
        elif tag == "tr" and self.row is not None:
            self.rows.append(self.row)
            self.row = None

    def handle_data(self, text):
        if self.cell is not None:
            self.cell.append(text)


source, catalog = map(Path, sys.argv[1:])
document = WorksheetIndex()
document.feed(source.read_text(encoding="utf-8"))
groups = defaultdict(set)
for row in document.rows:
    if len(row) != 2:
        continue
    name = r"[A-Z][A-Z0-9]*(?:[._][A-Z0-9]+)*"
    related = re.match(rf"^({name}(?:\s*[,/]\s*{name})*)(?=\s|$)", row[0])
    family = re.match(r"^([^:]+):", row[1])
    if related and family:
        groups[family[1]].update(re.findall(name, related[1]))
reference = set.union(*groups.values())
assert {"ABS", "FILTER", "XLOOKUP", "LAMBDA", "WEBSERVICE"} <= reference
registry = set(json.loads(catalog.read_text(encoding="utf-8")))
print(f"{len(reference)} documented names, {len(registry & reference)} registered, {len(reference - registry)} absent")
for family, names in sorted(groups.items()):
    print(f"{family}: {len(names & registry)}/{len(names)}")
print("Registered names outside the public index:", ", ".join(sorted(registry - reference)) or "none")
