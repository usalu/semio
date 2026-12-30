"""🌱️ Writes the en and de first-visit sample note fixtures and checks that no two blocks overlap.

Usage from the workspace root: python3 <this file>
"""
import json
from pathlib import Path

ASSETS = Path("✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📚️examples/🎬️demo-session/🖼️assets")

TEXT = {
    "en": {
        "document": "Welcome",
        "title": "Welcome to semio note",
        "intro": "An infinite canvas for notes. Pan and zoom, place blocks from the toolbar, and write wherever you like.",
        "names": ["Title", "Introduction", "Sticky note", "Second sticky note", "Checklist", "Board", "Chart", "Table", "Formula", "Sketch", "Idea", "Connector", "Result"],
        "sticky": "Press N and click to place a sticky note.",
        "sticky2": "Select blocks to move, align or group them.",
        "checklist": ("First steps", ["Write something", "Draw with the pencil (P)", "Export as PDF"]),
        "board": ("Project", ["To do", "Doing", "Done"], ["Collect ideas", "Sketch the layout", "Start a note"]),
        "chart": ("Hours per week", ["Plan", "Build", "Test"]),
        "columns": ["Task", "Owner", "Due"],
        "rows": [["Research", "Ada", "Monday"], ["Prototype", "Linus", "Friday"]],
        "idea": "Idea",
        "result": "Result",
        "link": "becomes",
    },
    "de": {
        "document": "Willkommen",
        "title": "Willkommen bei semio note",
        "intro": "Eine unendliche Leinwand für Notizen. Verschieben und zoomen, Blöcke aus der Werkzeugleiste setzen und schreiben, wo du willst.",
        "names": ["Titel", "Einleitung", "Haftnotiz", "Zweite Haftnotiz", "Checkliste", "Tafel", "Diagramm", "Tabelle", "Formel", "Skizze", "Idee", "Verbindung", "Ergebnis"],
        "sticky": "Drücke N und klicke, um eine Haftnotiz zu setzen.",
        "sticky2": "Wähle Blöcke aus, um sie zu verschieben, auszurichten oder zu gruppieren.",
        "checklist": ("Erste Schritte", ["Etwas schreiben", "Mit dem Stift zeichnen (P)", "Als PDF exportieren"]),
        "board": ("Projekt", ["Offen", "In Arbeit", "Erledigt"], ["Ideen sammeln", "Aufbau skizzieren", "Notiz beginnen"]),
        "chart": ("Stunden pro Woche", ["Planen", "Bauen", "Testen"]),
        "columns": ["Aufgabe", "Wer", "Bis"],
        "rows": [["Recherche", "Ada", "Montag"], ["Prototyp", "Linus", "Freitag"]],
        "idea": "Idee",
        "result": "Ergebnis",
        "link": "wird zu",
    },
}


def state(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def block(kind, ident, name, x, y, width, height, **fields):
    return {"kind": kind, "id": ident, "name": name, "x": x, "y": y, "width": width, "height": height, "rotation": 0, "visible": True, "locked": False, **fields}


def widget(kind, ident, name, x, y, width, height, value):
    return block("widget", ident, name, x, y, width, height, widget=kind, state=state(value))


def text(ident, name, x, y, width, height, words, size, weight):
    return block("text", ident, name, x, y, width, height, paragraphs=[{"runs": [{"text": words}]}], fontSize=size, fontWeight=weight, align="left")


def note(words):
    names = iter(words["names"])
    title, items = words["checklist"]
    board, columns, cards = words["board"]
    chart, labels = words["chart"]
    keys = ["a", "b", "c"]
    blocks = [
        text("sample-title", next(names), 0, 0, 880, 56, words["title"], 32, "bold"),
        text("sample-intro", next(names), 0, 64, 880, 56, words["intro"], 16, "normal"),
        widget("note.sticky", "sample-sticky-a", next(names), 0, 160, 200, 200, {"text": words["sticky"], "color": "yellow"}),
        widget("note.sticky", "sample-sticky-b", next(names), 240, 160, 200, 200, {"text": words["sticky2"], "color": "blue"}),
        widget("note.checklist", "sample-checklist", next(names), 480, 160, 320, 220, {"title": title, "items": {key: {"text": item, "checked": order == 1, "order": order} for order, (key, item) in enumerate(zip(keys, items), 1)}}),
        widget("note.kanban", "sample-board", next(names), 0, 420, 560, 300, {"title": board, "columns": {key: {"title": column, "order": order} for order, (key, column) in enumerate(zip(keys, columns), 1)}, "cards": {key: {"column": key, "text": card, "order": 1} for key, card in zip(keys, cards)}}),
        widget("note.chart", "sample-chart", next(names), 600, 420, 440, 300, {"chart": "bar", "title": chart, "points": {key: {"label": label, "value": value, "order": order} for order, (key, label, value) in enumerate(zip(keys, labels, [6, 14, 9]), 1)}}),
        block("table", "sample-table", next(names), 0, 760, 420, 140, columns=words["columns"], rows=[[{"content": cell} for cell in row] for row in words["rows"]]),
        block("math", "sample-formula", next(names), 460, 760, 260, 90, tex="e^{i\\pi} + 1 = 0", displayMode=True),
        block("stroke", "sample-sketch", next(names), 760, 760, 280, 100, points=[[0, 60], [30, 30], [60, 55], [95, 20], [130, 62], [165, 35], [200, 70], [240, 25], [280, 45]], strokeWidth=3, color=[0.1, 0.44, 0.76, 1]),
        widget("note.shape", "sample-idea", next(names), 0, 940, 200, 100, {"shape": "rounded", "fill": "yellow", "stroke": "default", "strokeWidth": 2, "dash": "solid", "text": words["idea"]}),
        widget("note.connector", "sample-link", next(names), 210, 960, 100, 60, {"from": {"blockId": "sample-idea", "anchor": "e"}, "to": {"blockId": "sample-result", "anchor": "w"}, "routing": "straight", "startCap": "none", "endCap": "arrow", "stroke": "default", "strokeWidth": 2, "dash": "solid", "label": words["link"]}),
        widget("note.shape", "sample-result", next(names), 320, 940, 200, 100, {"shape": "ellipse", "fill": "green", "stroke": "default", "strokeWidth": 2, "dash": "solid", "text": words["result"]}),
    ]
    return {"schema": "note.document", "id": "semio", "title": words["document"], "blocks": blocks, "gridVisible": True, "gridSpacing": 32, "gridSubdivisions": 4, "gridOpacity": 0.35, "snapEnabled": False, "snapGridSpacing": 8, "pencilWidth": 3, "eraserRadius": 12, "assets": {}}


for language, words in TEXT.items():
    document = note(words)
    for i, a in enumerate(document["blocks"]):
        for b in document["blocks"][i + 1:]:
            apart = a["x"] + a["width"] <= b["x"] or b["x"] + b["width"] <= a["x"] or a["y"] + a["height"] <= b["y"] or b["y"] + b["height"] <= a["y"]
            assert apart, (language, a["id"], b["id"])
    path = ASSETS / f"🔣️sample-{language}.json"
    path.write_text(json.dumps(document, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(path, len(document["blocks"]), "blocks")
