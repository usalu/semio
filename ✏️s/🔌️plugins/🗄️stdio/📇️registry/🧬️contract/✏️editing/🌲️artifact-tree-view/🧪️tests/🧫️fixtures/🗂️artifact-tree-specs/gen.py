"""Generates the field-group cases of the spec fixture from the spec table and keeps the hand-written XML and tagged-JSON cases."""
import json, re, sys, os
here = os.path.dirname(os.path.abspath(__file__))
src = open(os.path.join(here, "../../../🗂️artifact-tree-specs/🦀️.rs"), encoding="utf8").read()
controller = {"zip": "s.stdio.zip@2.0/base#editor", "gif": "s.stdio.gif@89a/base#editor", "csv": "s.stdio.csv@rfc4180/*#editor", "tsv": "s.stdio.tsv@iana/*#editor", "txt": "s.stdio.txt@utf-8/*#editor", "md": "s.stdio.md@commonmark/*#editor", "gltf": "s.stdio.gltf@2.0/*#editor", "obj": "s.stdio.obj@3.0/geometry#editor", "stl": "s.stdio.stl@ascii/*#editor", "ply": "s.stdio.ply@1.0/*#editor", "dxf": "s.stdio.dxf@r12/header#editor", "dwg": "s.stdio.dwg@ac1018/*#editor", "bcf": "s.stdio.bcf@2.1/markup#editor", "pdf": "s.stdio.pdf@1.7/*#editor", "las": "s.stdio.las@1.0/header#editor", "mp3": "s.stdio.mp3@mpeg1-layer3/*#editor", "mp4": "s.stdio.mp4@isobmff/*#editor", "avi": "s.stdio.avi@1.0/hdrl#editor", "wav": "s.stdio.wav@riff-pcm/*#editor", "tiff": "s.stdio.tiff@6.0/baseline#editor", "epw": "s.stdio.epw@energyplus/*#editor", "step": "s.stdio.step@ap214/base#editor", "idml": "s.stdio.idml@8.0/*#editor"}
def controller_of(kind):
    return controller.get(kind) or "s.stdio.semio@v1/%s#editor" % kind.split("/")[1]
groups_re = re.compile(r'(fields|chunked)\(&\[(.*?)\], (?:(\d+), )?"(.*?)", "(.*?)", "(.*?)", "(.*?)", "(.*?)", (NONE|NAMED|VARIANT|&\[.*?\])\)')
cases = []
for m in re.finditer(r'ArtifactTreeSpec \{\s*kind: "([\w/]+)",\s*title_en: "[^"]*",\s*title_de: "[^"]*",\s*groups: &\[(.*?)\],\s*names:', src, re.S):
    kind, body = m.group(1), m.group(2)
    groups = []
    for g in groups_re.finditer(body):
        path = [x.strip().strip('"') for x in g.group(2).split(",")]
        lf = {"NONE": [], "NAMED": ["name"], "VARIANT": ["@variant"]}.get(g.group(9))
        if lf is None:
            lf = [x.strip().strip('"') for x in g.group(9)[2:-1].split(",") if x.strip()]
        groups.append(dict(path=path, chunk=int(g.group(3) or 0), en=g.group(4), item=g.group(7), lf=lf))
    if not groups or kind in ("docx", "xlsx", "pptx", "svg", "xml", "html", "json"):
        continue
    value = {"schema": "s"}
    expect = {"": []}
    counts = {}
    for index, g in enumerate(groups):
        items = []
        for n in (1, 2):
            if g["lf"] == ["@variant"]:
                items.append({"line": {"a": 1}})
            elif g["lf"]:
                items.append({f: "v_%s%d" % (f, n) for f in g["lf"]})
            else:
                items.append({"x": n})
        node = value
        for step in g["path"][:-1]:
            node = node.setdefault(step, {})
        node[g["path"][-1]] = items
        expect[""].append(dict(label=g["en"], description="2"))
        def row(n, item):
            if g["lf"] == ["@variant"]:
                name = "line"
            elif g["lf"]:
                name = " ".join(item[f] for f in g["lf"])
            else:
                name = None
            label = "%s %d%s" % (g["item"], n, (" · " + name) if name else "")
            k = len(item)
            return dict(label=label, description="%d field%s" % (k, "" if k == 1 else "s"))
        rows = [row(n + 1, item) for n, item in enumerate(items)]
        if g["chunk"]:
            expect[str(index)] = [dict(label="%s 1–2" % g["item"], description="2")]
            expect["%d.0" % index] = rows
            counts[str(index)] = dict(path=g["path"], chunk=g["chunk"])
        else:
            expect[str(index)] = rows
            counts[str(index)] = dict(path=g["path"], chunk=0)
    cases.append(dict(id=kind.replace("/", "-") + "-groups", controller=controller_of(kind), value=value, expect=expect, oracleCounts=counts))
hand = json.load(open(os.path.join(here, "hand.json"), encoding="utf8"))
out = dict(cases=hand["cases"] + cases)
json.dump(out, open(os.path.join(here, "🔣️.json"), "w", encoding="utf8"), ensure_ascii=False, indent=1)
print(len(out["cases"]))
