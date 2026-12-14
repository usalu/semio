"""📝 Writes the proven plant candidate of the plant ticket (`🗑️generated/volume-cure/landed/<plant>.json`) to `🗑️generated/fable-plants-components/cand/<plant>.json` with its `omitted` decisions handcrafted: no count of zero crown masses, singular for one, and the English twig clause that the German text already has. Only decision texts change; the file keeps its layout. Usage: python3 texts.py <plant>..."""
import json, re, sys, pathlib

HERE = pathlib.Path(__file__).resolve().parent
LANDED = HERE.parent.parent / "STAFFAGE-PLANT-COLLECTION-WAVE" / "🗑️generated" / "volume-cure" / "landed"
OUT = HERE.parent / "🗑️generated" / "fable-plants-components" / "cand"
TWIGS = {
    ("common-ash", "100"): ("the finest shoots and every mark", "the finest shoots beyond the one shoot per crown mass (carried from 1:50, at least 18 mm thick) and every mark"),
    ("common-ash", "200"): ("; shoots, the outer", "; shoots beyond the one shoot per crown mass (carried from 1:100, at least 36 mm thick), the outer"),
    ("common-ash", "500"): ("every side branch and shoot, all texture", "every side branch and the shoots beyond the one shoot per crown mass (carried from 1:200, at least 90 mm thick), all texture"),
    ("horse-chestnut", "500"): ("every side branch and twig, all texture", "every side branch and the twigs beyond the one twig per crown mass (carried from 1:200, at least 90 mm thick), all texture"),
    ("european-beech", "500"): ("every side branch and twig, all texture", "every side branch and the twigs beyond the one twig per crown mass (carried from 1:200, at least 90 mm thick), all texture"),
}


def crafted(plant, scale, text):
    en, de = text["en"], text["de"]
    if (plant, scale) in TWIGS:
        old, new = TWIGS[(plant, scale)]
        assert old in en, (plant, scale, en)
        en = en.replace(old, new)
    en = re.sub(r"^Omitted: 0 crown masses that rise at most \d+ mm out of their neighbours; (.)", lambda m: "Omitted: " + m.group(1), en)
    de = re.sub(r"^Weggelassen: 0 Kronenmassen, die höchstens \d+ mm aus ihren Nachbarn ragen; (.)", lambda m: "Weggelassen: " + m.group(1), de)
    en = re.sub(r"^Omitted: 1 crown masses that rise ", "Omitted: 1 crown mass that rises ", en)
    en = en.replace("out of their neighbours", "out of its neighbours") if en.startswith("Omitted: 1 crown mass ") else en
    de = re.sub(r"^Weggelassen: 1 Kronenmassen, die (höchstens \d+ mm) aus ihren Nachbarn ragen", r"Weggelassen: 1 Kronenmasse, die \1 aus ihren Nachbarn ragt", de)
    return {"en": en, "de": de}


OUT.mkdir(parents=True, exist_ok=True)
for plant in sys.argv[1:]:
    raw = (LANDED / f"{plant}.json").read_text(encoding="utf-8")
    doc = json.loads(raw)
    out = raw
    for scale, rep in doc["asset"]["representations"].items():
        text = (rep.get("decisions") or {}).get("omitted")
        if not text:
            continue
        new = crafted(plant, scale, text)
        for lang in ("en", "de"):
            if new[lang] != text[lang]:
                a, b = json.dumps(text[lang], ensure_ascii=False), json.dumps(new[lang], ensure_ascii=False)
                assert out.count(a) == 1, (plant, scale, lang, out.count(a))
                out = out.replace(a, b)
                print(f"{plant} 1:{scale} {lang}: {new[lang]}")
    after = json.loads(out)
    for scale, rep in after["asset"]["representations"].items():
        if rep.get("decisions"):
            rep["decisions"]["omitted"] = doc["asset"]["representations"][scale]["decisions"].get("omitted")
            if rep["decisions"]["omitted"] is None:
                del rep["decisions"]["omitted"]
    assert after == doc, plant
    (OUT / f"{plant}.json").write_text(out, encoding="utf-8")
    print(f"{plant}: {len(raw)} -> {len(out)} characters")
