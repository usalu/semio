"""Writes the schema-valid test fixtures of the style dimension from the sample figure: a fixture style and its rendition (shapes copied, swatches added; test data only, never catalog content)."""
import copy, json, pathlib, sys
S = pathlib.Path(sys.argv[1])
asset = json.loads((S / "🧫️fixtures/👤️sample-figure/🔣️.json").read_text(encoding="utf8"))["asset"]
rep = asset["representations"]["50"]
text = lambda en, de: {"en": en, "de": de}
style = {
    "$schema": "../../../🧬️schema/🎭️style/🔣️.json",
    "version": "semio.staffage-style/v1",
    "style": {
        "id": "goofy",
        "title": text("Goofy (fixture)", "Goofy (Fixture)"),
        "summary": text("Test fixture of the style registry: one flat palette and a brush outline.", "Test-Fixture des Stilregisters: eine flache Palette und eine Pinselkontur."),
        "rendition": "file",
        "envelope": {"tolerance": 0.25},
        "pens": {"50": rep["pens"]},
        "hatches": copy.deepcopy(rep["hatches"]),
        "swatches": {
            "ink": {"title": text("Ink", "Tusche"), "light": "#1b1b1f", "dark": "#f4f1ea"},
            "skin": {"title": text("Skin", "Haut"), "light": "#f2c9a0", "dark": "#c99a72"},
            "cloth": {"title": text("Cloth", "Stoff"), "light": "#d7263d", "dark": "#a31d2e"},
            "ground": {"title": text("Ground", "Boden"), "light": "#7bbf5a", "dark": "#4f8a38"},
        },
        "ink": {"light": "#1b1b1f", "dark": "#f4f1ea"},
        "paper": {"light": "#fffdf5", "dark": "#14161c"},
        "paint": {"fill": {"kind": "flat"}, "outline": {"factor": 2.5, "cap": "round", "join": "round", "texture": "brush"}, "light": {"azimuthDeg": 135}},
    },
}
def swatch(shape):
    if shape["role"] == "ground":
        return "ground"
    return "skin" if shape["bone"] in ("head", "arm-l", "arm-r") else "cloth"
geometry = {view: [{**shape, "swatch": swatch(shape)} for shape in rep["geometry"][view]] for view in ("elevation", "front", "plan")}
rendition = {
    "$schema": "../../../🧬️schema/🎭️style/🔣️.json",
    "version": "semio.staffage-style/v1",
    "rendition": {
        "asset": "sample-figure",
        "style": "goofy",
        "provenance": {"author": "Semio staffage test fixture", "method": "handcrafted", "created": "2026-11-29", "notes": text("Fixture: the shapes of the sample figure with swatches; not catalog content.", "Fixture: die Formen der Beispielfigur mit Farbflächen; kein Katalogcontent.")},
        "representations": {
            "50": {
                "status": "authored",
                "denominator": 50,
                "validRange": {"minDenominator": 20, "maxDenominator": 75},
                "geometry": geometry,
                "decisions": {"essence": text("The sample figure in a flat palette.", "Die Beispielfigur in flacher Palette."), "proportions": text("Unchanged: the envelope stays at zero.", "Unverändert: die Hüllbox bleibt bei null."), "simplified": text("Nothing.", "Nichts."), "omitted": text("Nothing.", "Nichts.")},
            }
        },
    },
}
for name, doc in (("style", style), ("rendition", rendition)):
    folder = S / "🧫️fixtures/🎭️styles" / name
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "🔣️.json").write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
print("ok")
