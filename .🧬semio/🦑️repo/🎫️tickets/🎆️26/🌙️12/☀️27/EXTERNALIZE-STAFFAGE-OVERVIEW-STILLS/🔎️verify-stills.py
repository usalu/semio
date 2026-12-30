"""🔎️ Verify generated overview sheets and their document metadata in a staged site."""
import json
import sys
from html.parser import HTMLParser
from pathlib import Path
from xml.etree import ElementTree


class Metadata(HTMLParser):
    def __init__(self):
        super().__init__()
        self.active = False
        self.text = ""

    def handle_starttag(self, tag, attrs):
        self.active = tag == "script" and dict(attrs).get("id") == "staffage-still-spans"

    def handle_data(self, data):
        if self.active:
            self.text += data

    def handle_endtag(self, tag):
        if tag == "script":
            self.active = False


def verify(root):
    document = Metadata()
    document.feed((root / "index.html").read_text(encoding="utf-8"))
    spans = json.loads(document.text)
    assert spans and "hero" in spans
    ns = "{http://www.w3.org/2000/svg}"
    full = ElementTree.parse(root / "staffage-overview.svg").getroot()
    phone = ElementTree.parse(root / "staffage-overview-phone.svg").getroot()
    assert full.tag == phone.tag == ns + "svg"
    ids = [{node.get("id") for node in sheet.iter() if node.get("id")} for sheet in (full, phone)]
    for name, figures in spans.items():
        assert "staffage-still-" + name in ids[0]
        for figure in figures:
            for view in ("elevation", "front", "plan"):
                assert "staffage-ink-" + view + "-" + figure["id"] in ids[0]
        if name != "hero" and not name.endswith("-wide"):
            assert "staffage-still-" + name in ids[1]
            for figure in figures:
                assert "staffage-ink-elevation-" + figure["id"] in ids[1]
    for sheet, present in zip((full, phone), ids):
        for use in sheet.iter(ns + "use"):
            assert (use.get("href") or "").removeprefix("#") in present
    print(f"Verified {len(spans)} overview symbol groups in {root}")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
