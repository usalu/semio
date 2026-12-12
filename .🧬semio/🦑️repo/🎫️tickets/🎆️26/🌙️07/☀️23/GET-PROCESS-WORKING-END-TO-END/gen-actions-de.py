"""🇩🇪 Generates the German variants `process-actions-place-de.json` and `process-actions-remove-workshop-machine-de.json` from their generated English scenarios: every catalogue, machine and capability label comes from the catalogs' own `de` text, every fixed UI label from the editor terminology, and a switch step selects German through the Settings language control. A leftover English UI token fails generation."""
import json
import re
from pathlib import Path

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
process = root / "✏️s/🔌️plugins/🏭️process"
subset = process / "🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any"

LABELS = {}


def collect(node):
    if isinstance(node, dict):
        if set(node) == {"en", "de"} and all(isinstance(v, str) for v in node.values()):
            LABELS.setdefault(node["en"], node["de"])
        for value in node.values():
            collect(value)
    elif isinstance(node, list):
        for value in node:
            collect(value)


rust = (subset / "🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🦀️.rs").read_text(encoding="utf-8")
for en, de in re.findall(r'CatalogText::new\("([^"]+)", "([^"]+)"\)', rust):
    LABELS.setdefault(en, de)
demo = (subset / "🖼️assets/🎬️demo/🗣️.dsl.semio").read_text(encoding="utf-8")
for en, de in re.findall(r'label=en="([^"]+)" de=("[^"]*"|\S+)', demo):
    LABELS.setdefault(en, de.strip('"'))
for catalog in sorted((process / "🧩️extensions").glob("*/🧩️component/🔣️.json")):
    payload = json.loads(catalog.read_bytes())["manifest"]["topicContributions"][0]["payload"]
    collect(payload["label"])
    collect(json.loads(payload["machinesJson"]))

UI = {
    "Artifact": "Dokument",
    "Catalogue": "Katalog",
    "Inspection": "Inspektion",
    "Workshop": "Werkstatt",
    "History": "Verlauf",
    "Place capability": "Fähigkeit platzieren",
    "Remove Machine": "Maschine entfernen",
}
FRAGMENTS = [
    (r"/Kind:?\s*Cut/", r"/Art:?\s*Schnitt/"),
    (r"/Capability:?\s*Cut/", r"/Fähigkeit:?\s*Schneiden/"),
    (r"/Machine:?\s*Generic Saw/", r"/Maschine:?\s*Generischer Sägeautomat/"),
    ("Machine:", "Maschine:"),
    ("Capability:", "Fähigkeit:"),
    ("Enabled:", "Aktiviert:"),
    ("Rules:", "Regeln:"),
    ("Tool:", "Werkzeug:"),
    ("Duration:", "Dauer:"),
    ("Kind:", "Art:"),
    ("/Capability/", "/Fähigkeit/"),
    ("Placement blocked", "Platzierung blockiert"),
    ("Placement allowed with warning", "Platzierung mit Warnung erlaubt"),
    ("'STEPS'", "'SCHRITTE'"),
]
LEFTOVER_QUOTED = ["Catalogue", "Artifact", "Inspection", "Workshop", "Place capability", "Remove Machine", "STEPS"]
LEFTOVER_LABELS = ["Machine:", "Capability:", "Rules:", "Tool:", "Duration:", "Kind:", "Enabled:"]
language = next(s for s in json.loads((ticket / "process-actions-locale.json").read_text(encoding="utf-8")) if s["name"].startswith("L1 choose German"))
steps_counter = r"window.__h.steps=()=>{const m=document.body.innerText.match(/(\d+)\/(\d+) Schritte · ([\d.]+(?:e-?\d+)?) m³/);if(m)return {k:+m[1],n:+m[2],vol:+m[3]};const f=document.body.innerText.match(/(\d+)\/(\d+) Schritte · (Preview failed[^\n]{0,80}|Vorschau[^\n]{0,80})/);return f?{k:+f[1],n:+f[2],vol:null,preview:f[3]}:null};"
PANELS = ["Dokument", "Katalog", "Inspektion", "Werkstatt", "Verlauf"]


def word(token):
    if token in UI:
        return UI[token]
    if " — " in token:
        return " — ".join(word(part) for part in token.split(" — "))
    if token in LABELS:
        return LABELS[token]
    if token.isupper() and token.title() in LABELS:
        return LABELS[token.title()].upper()
    return token


def quoted(text):
    return re.sub(r"(['\"])([^'\"\\\n]{0,80})\1", lambda m: m.group(1) + word(m.group(2)) + m.group(1), text)


PROTECTED = ("Crosscut To Length", "Cut Lap Joint", "Drill Dowel Hole", "Insert Dowel")


def named(text):
    for en in sorted((label for label in LABELS if len(label) >= 6 and " " in label or label in ("Crosscut", "Rip Cut")), key=len, reverse=True):
        text = re.sub(r"(?<!\w)" + re.escape(en) + r"(?!\w)(?! To Length)", LABELS[en], text)
    return text


def translate(text):
    text = quoted(text.replace("\\u2014", "—"))
    text = named(text)
    for before, after in FRAGMENTS:
        text = text.replace(before, after)
    return text


def variant(name):
    scenario = json.loads((ticket / f"process-actions-{name}.json").read_text(encoding="utf-8"))
    switch = dict(language, name="DE0 choose German using the labeled Settings language control")
    check = {"name": "DE1 German panel titles and the German timeline counter replace the English ones", "settleMs": 300, "timeoutMs": 60000,
             "js": "(async()=>{const h=window.__h;" + steps_counter + "const want=%s;const tabs=()=>[...document.querySelectorAll('button[data-slot=panel-tab-button]')].map(b=>b.getAttribute('aria-label'));await h.until(()=>want.every(w=>tabs().includes(w)),60000,'German panel titles '+h.json(tabs()));await h.openActionsPane();await h.until(()=>/\\d+\\/\\d+ Schritte ·/.test(document.body.innerText),60000,'German timeline counter');return h.json(tabs())})()" % json.dumps(PANELS, ensure_ascii=False)}
    result = []
    for index, step in enumerate(scenario):
        converted = {key: (translate(value) if key in ("js", "pointer", "until", "input") else value) for key, value in step.items()}
        converted["name"] = "DE " + step["name"] if index else step["name"]
        result.append(converted)
        if index == 0:
            result.extend([switch, check])
    text = "\n".join(step.get(key, "") for step in result[3:] for key in ("js", "pointer", "until", "input"))
    left = [token for token in LEFTOVER_QUOTED if re.search(r"['\"]" + re.escape(token) + r"['\"]", text)] + [token for token in LEFTOVER_LABELS if token in text]
    assert not left, f"{name}: English UI tokens left after translation: {left}"
    (ticket / f"process-actions-{name}-de.json").write_text(json.dumps(result, ensure_ascii=False, indent=1), encoding="utf-8")


for scenario_name in ("place", "remove-workshop-machine"):
    variant(scenario_name)
