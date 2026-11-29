"""📝️ The decision notes of the recipes, said in words: notes.py [--stems] <id>… reads `people/<id>.json` and writes `notes.<scale>.silhouette` (en, de) from what the recipe does at that scale: the parts drawn as their body solids, the parts added because no shape drew them, the pieces and lines left out, the strokes shortened, the quilt baffles. Part ids become words through `glossary.json` (an ordered list of [pattern, en, de], the first pattern found in the stem wins; a stem is the id without its side, its number and its finger letters); `--stems` only lists the stems the glossary lacks."""
import json, os, re, sys
here = os.path.dirname(os.path.abspath(__file__))
glossary = json.load(open(os.path.join(here, "glossary.json")))
args = sys.argv[1:]; only = "--stems" in args; names = [a for a in args if a != "--stems"]
def stem(i): return re.sub(r"-(\d+[a-c]?|[lr]|[lr]-\d+[a-c]?|l\d)$", "", re.sub(r"-[lr](-|$)", r"\1", i))
missing = set()
def words(ids, lang):
    out = []
    for s in sorted({stem(i) for i in ids}):
        hit = next((g for g in glossary if re.search(g[0], s)), None)
        if hit is None: missing.add(s); continue
        w = hit[1 + lang]
        if w and w not in out: out.append(w)
    return ", ".join(out)
for name in names:
    path = os.path.join(here, "people", f"{name}.json"); r = json.load(open(path)); notes = {}
    scales = sorted({s for k in ("lofts", "loftAs", "adds", "tubes", "boxes", "capsules", "bodies", "removes", "sets", "renames", "baffles", "outlines") for s in r.get(k, {})}, key=int)
    for scale in scales:
        g = lambda k: r.get(k, {}).get(scale, [])
        drawn = list(g("lofts")) + [x[0] for x in g("loftAs")] + list(g("tubes")) + list(g("boxes")) + [x[0] for x in g("capsules") if len(x) < 3] + [x[0] for x in g("bodies") if len(x) < 3] + [n for v in (r.get("renames", {}).get(scale, {}) or {}).values() for _, n in v]
        added = [x[0] for x in g("adds")] + [x[0] for x in g("capsules") if len(x) > 2] + [x[0] for x in g("bodies") if len(x) > 2]
        removed = [n for v in (r.get("removes", {}).get(scale, {}) or {}).values() for n in v if not re.search(r"-(fill-\w+|\d+|l\d)$", n) or stem(n) not in {stem(d) for d in drawn}]
        pieces = [n for v in (r.get("removes", {}).get(scale, {}) or {}).values() for n in v if n not in removed]
        trimmed = [x[1] for x in g("sets") if "points" in x[2]]
        outlined = [s.split("=")[0] for v in (r.get("outlines", {}).get(scale, {}) or {}).values() for s in v]
        baffles = len(r.get("baffles", {}).get(scale, {}))
        en, de = [], []
        if drawn: en.append(f"Drawn as the body solids themselves, the same solid in the three views: {words(drawn, 0)}."); de.append(f"Als die Körper selbst gezeichnet, derselbe Körper in den drei Ansichten: {words(drawn, 1)}.")
        if added: en.append(f"Added as shapes of their own, because the body has them and no shape drew them: {words(added, 0)}."); de.append(f"Als eigene Formen ergänzt, weil der Körper sie hat und keine Form sie zeichnete: {words(added, 1)}.")
        if outlined: en.append(f"Drawn as the outline of their body solids in one view: {words(outlined, 0)}."); de.append(f"Als Umriss ihrer Körper in einer Ansicht gezeichnet: {words(outlined, 1)}.")
        if baffles: en.append(f"{baffles} quilt baffles are drawn as skinned lofts through nine cuts of their mound instead of the prism up to its highest point."); de.append(f"{baffles} Kammern der Decke sind als mitgeführte Lofts durch neun Schnitte ihres Hügels gezeichnet statt als Prisma bis zu seinem höchsten Punkt.")
        if pieces: en.append("The pieces an earlier round had stacked beside these shapes are gone."); de.append("Die Stücke, die eine frühere Runde neben diese Formen gelegt hatte, entfallen.")
        if removed: en.append(f"Left out, because the shapes above take their place or their pen width covered a gap of the body: {words(removed, 0)}."); de.append(f"Entfallen, weil die Formen oben an ihre Stelle treten oder ihre Strichbreite einen Spalt des Körpers überdeckte: {words(removed, 1)}.")
        if trimmed: en.append(f"Shortened to end on the body: {words(trimmed, 0)}."); de.append(f"Gekürzt, sodass sie auf dem Körper enden: {words(trimmed, 1)}.")
        if en: notes[scale] = {"silhouette": {"en": " ".join(en), "de": " ".join(de)}}
    if not only:
        r["notes"] = notes
        open(path, "w").write(json.dumps(r, indent=None if "shapes" in r else 2, ensure_ascii=False) + "\n")
if missing: print("glossary lacks: " + " ".join(sorted(missing)))
elif not only: print("notes written for " + ", ".join(names))
