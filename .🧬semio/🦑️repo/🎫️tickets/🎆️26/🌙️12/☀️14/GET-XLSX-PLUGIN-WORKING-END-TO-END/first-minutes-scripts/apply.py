"""✂️ Applies one edit identically to the stage, the web shell tree and the component tree wherever the file exists."""
import hashlib, json, os, sys
W = "/Users/ueli/.l/3f08"
F, N, R = W + "/xlsx-work/features-large", W + "/xlsx-next", W + "/xlsx-rebased"
STAGE = F + "/stage.json"

def stage(rel):
    held = f"{F}/tree/{rel}"
    d = json.load(open(STAGE, encoding="utf-8"))
    if rel not in d["bases"]:
        source = f"{N}/{rel}"
        if os.path.exists(source):
            data = open(source, "rb").read()
            digest = hashlib.sha256(data).hexdigest()
            open(f"{F}/base/{digest}", "wb").write(data)
            d["bases"][rel] = digest
            os.makedirs(os.path.dirname(held), exist_ok=True)
            open(held, "wb").write(data)
        else:
            d["bases"][rel] = None
        json.dump(d, open(STAGE, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    return held

def targets(rel):
    held = stage(rel)
    return [p for p in (held, f"{N}/{rel}", f"{R}/{rel}") if os.path.exists(p)]

def edit(rel, old, new, count=1):
    paths = targets(rel)
    assert paths, rel
    texts = [open(p, encoding="utf-8").read() for p in paths]
    bad = [(p[len(W):][:30], t.count(old), new in t) for p, t in zip(paths, texts) if t.count(old) != count]
    pending = [(p, t) for p, t in zip(paths, texts) if not (new in t and (t.count(old) != count or old in new))]
    for p, t in pending:
        assert t.count(old) == count, (rel[-70:], old[:70], p[len(W):][:30], t.count(old))
    for p, t in pending:
        open(p, "w", encoding="utf-8").write(t.replace(old, new))

def put(rel, content, only_missing=False):
    held = stage(rel)
    for p in (held, f"{N}/{rel}", f"{R}/{rel}"):
        os.makedirs(os.path.dirname(p), exist_ok=True)
        open(p, "w", encoding="utf-8").write(content)

E = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"
I = E + "🗣️Interpreter/"
X = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/"

def web(rel, old, new):
    """🕸️ For a web shell file the stage does not hold: the web shell tree, and the component tree where its older copy has the same text."""
    for root in (R, N):
        p = f"{root}/{rel}"
        text = open(p, encoding="utf-8").read()
        if new in text and (old not in text or old in new):
            continue
        if root == N and text.count(old) != 1:
            print("skipped in component tree:", rel[-60:], old[:50])
            continue
        assert text.count(old) == 1, (rel[-60:], old[:60], text.count(old))
        open(p, "w", encoding="utf-8").write(text.replace(old, new))

def some(rel, old, new):
    """🌗️ For a web shell file whose older copies are shaped differently: every tree that has this text once; the web shell tree must be one of them unless `old` is the older shape."""
    done = []
    for p in targets(rel):
        text = open(p, encoding="utf-8").read()
        if text.count(old) == 1 and not (new in text and old in new):
            open(p, "w", encoding="utf-8").write(text.replace(old, new))
            done.append(p[len(W) + 1:][:24])
    print(rel[-40:], old.strip()[:40].replace("\n", " "), "->", done)
