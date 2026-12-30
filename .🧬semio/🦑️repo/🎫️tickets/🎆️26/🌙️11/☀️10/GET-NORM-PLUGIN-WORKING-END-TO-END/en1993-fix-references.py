"""🔗 Corrects wrong references in the EN 1993 fixtures and points the pile rows to existing rows and gives the pipe row `pipe-1` the length and class of the row it was copied from. Dry run without `--apply`; a second run changes nothing. Usage: en1993-fix-references.py <any-root> [--apply]"""
import copy, json, os, re, sys

ROOT, APPLY = sys.argv[1], "--apply" in sys.argv
FIXTURES = [ROOT + "/🖼️assets", ROOT + "/🧪️tests/🧫️fixtures", ROOT + "/🎬️scene/🧪️tests/🧫️fixtures"]
SECTION = re.compile(r'("id": "param-1(?:-\d+)?",\s*"sectionId": )"sec-heb240"')
PILE_SECTION = re.compile(r'("id": "(?:pile|pad)-\d+[^"]*",\s*"sectionId": )"sec-heb240"')
PILE_MATERIAL = re.compile(r'("id": "(?:pile|pad)-\d+[^"]*",\s*"sectionId": "[^"]*",\s*"materialId": )"mat-s355"')
JOINT = re.compile(r'("id": "(?:joint-plate|foundation)-1(?:-\d+)?",\s*"jointId": )"member-b1(-alt)?"')
NEW_JOINT = re.compile(r'("(?:newJointId|jointId)": )"member-b1-alt"')
EMPTY = re.compile(r'("id": "joint-plate-1",\s*"jointId": )""')
PIPE = re.compile(r'("id": "pipe-1",(?:(?!"id":)[^}])*?"length": )0(?:\.0)?(,\s*"fabricationClass": )"Unset"')


def documents(tree):
    if isinstance(tree, dict):
        if isinstance(tree.get("members"), list) and "loadCases" in tree:
            yield tree
        else:
            for v in tree.values():
                yield from documents(v)
    elif isinstance(tree, list):
        for v in tree:
            yield from documents(v)


def leaves(tree, path=""):
    if isinstance(tree, dict):
        for k, v in tree.items():
            yield from leaves(v, f"{path}.{k}")
    elif isinstance(tree, list):
        for i, v in enumerate(tree):
            yield from leaves(v, f"{path}[{i}]")
    else:
        yield path, tree


def corrected(text, has_section, has_material):
    if not has_section:
        text = SECTION.sub(r'\1"sec-heb260"', text)
        text = PILE_SECTION.sub(r'\1"sec-heb260"', text)
    if not has_material:
        text = PILE_MATERIAL.sub(r'\1"mat-s460"', text)
    text = JOINT.sub(lambda m: m[1] + ('"joint-w1"' if m[2] else '"joint-j1"'), text)
    text = NEW_JOINT.sub(r'\1"joint-w1"', text)
    return PIPE.sub(r'\g<1>6.0\2"B"', text)


def main():
    changed, kinds, wrong = {}, {}, []
    for root in FIXTURES:
        for folder, _, files in os.walk(root):
            texts = {f: open(os.path.join(folder, f), encoding="utf-8").read() for f in files if f.endswith(".json")}
            docs = [d for t in texts.values() for d in documents(json.loads(t))]
            has_section = bool(docs) and any(s["id"] == "sec-heb240" for d in docs for s in d["sections"])
            has_material = bool(docs) and any(m["id"] == "mat-s355" for d in docs for m in d["materials"])
            for name, text in texts.items():
                new = corrected(text, has_section, has_material)
                if "change-joint-plate-group-method" in folder:
                    new = EMPTY.sub(r'\1"joint"', new)
                for d in documents(json.loads(new)):
                    joints, sections = {j["id"] for j in d["joints"]}, {s["id"] for s in d["sections"]}
                    wrong += [(folder, name, r["id"]) for c in ("jointPlates", "foundationBlocks") for r in d.get(c, []) if r["jointId"] not in joints]
                    wrong += [(folder, name, r["id"]) for r in d.get("parametricSections", []) if r["sectionId"] not in sections]
                    wrong += [(folder, name, r["id"]) for r in d.get("piles", []) if r["id"] != "pile" and (r["sectionId"] not in sections or r["materialId"] not in {m["id"] for m in d["materials"]})]
                if new == text:
                    continue
                before, after = dict(leaves(json.loads(text))), dict(leaves(json.loads(new)))
                assert before.keys() == after.keys()
                for path in before:
                    if before[path] != after[path]:
                        key = (path.rsplit(".", 1)[-1], str(before[path]), str(after[path]))
                        kinds[key] = kinds.get(key, 0) + 1
                changed[os.path.join(folder, name)] = new
    dsl = ROOT + "/🖼️assets/🏗️steel-showcase/🏗️steel-showcase/🗣️.dsl.semio"
    text = open(dsl, encoding="utf-8").read()
    new = re.sub(r"(?m)^(\s*pipe-1 0\.012 0\.3 1 0\.5 9000 235000000) 0 unset ", r"\1 6 b ", text)
    if new != text:
        changed[dsl] = new
    dsl = ROOT + "/🖼️assets/🔩️high-strength-connection/🔩️high-strength-connection/🗣️.dsl.semio"
    text = open(dsl, encoding="utf-8").read()
    new = text.replace("  pile-1 sec-heb240 mat-s355 ", "  pile-1 sec-heb260 mat-s460 ")
    if new != text:
        changed[dsl] = new
    source = ROOT + "/🧬️schema/📸️snapshot/🦀️.rs"
    text = open(source, encoding="utf-8").read()
    new = text.replace("        pipeline.length = 0.0;\n        pipeline.fabrication_class = FabricationToleranceClass::Unset;\n", "")
    if new != text:
        changed[source] = new
    for key, count in sorted(kinds.items()):
        print(count, *key)
    print("files", len(changed), "wrong references left", len(wrong), wrong[:5])
    if APPLY:
        for path, new in changed.items():
            with open(path + ".new", "w", encoding="utf-8") as out:
                out.write(new)
            os.replace(path + ".new", path)
        print("applied")


main()
