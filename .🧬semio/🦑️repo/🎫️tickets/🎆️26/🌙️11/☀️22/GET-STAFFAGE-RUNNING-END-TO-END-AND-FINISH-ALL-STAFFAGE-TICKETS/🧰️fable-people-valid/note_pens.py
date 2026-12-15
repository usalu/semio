"""🖊️ Writes down the pens a candidate gives thin parts: `python3 note_pens.py <catalog json> <candidate json>` compares the `penMm` of every drawn shape of the candidate with the catalog file and adds to the decision `thinElements` of each scale one sentence that names the shapes with a firmer outline and their pens (replacing the sentence of an earlier run), in the text of the candidate."""
import re
import sys

import edit

EN = " Firmer outlines so that thin parts print to both ends of the band: "
DE = " Kräftigere Umrisse, damit dünne Teile bis zu beiden Enden des Bands drucken: "
live, doc = edit.Doc(sys.argv[1]), edit.Doc(sys.argv[2])
for scale, rep in doc.asset["representations"].items():
    if rep.get("status") != "authored":
        continue
    old = {(view, shape["id"]): shape.get("penMm") for view in ("elevation", "front", "plan") for shape in live.asset["representations"][scale]["geometry"][view]}
    pens = {}
    for view in ("elevation", "front", "plan"):
        for shape in rep["geometry"][view]:
            if shape.get("penMm") is not None and (view, shape["id"]) in old and old[(view, shape["id"])] != shape["penMm"]:
                pens[shape["id"]] = max(pens.get(shape["id"], 0), shape["penMm"])
    path = ("asset", "representations", scale, "decisions", "thinElements")
    text = doc.get(path)
    en = re.sub(re.escape(EN) + r".*?mm\.$", "", text["en"])
    de = re.sub(re.escape(DE) + r".*?mm\.$", "", text["de"])
    if pens:
        en += EN + ", ".join(f"{ident} {mm:.2f} mm" for ident, mm in sorted(pens.items())) + "."
        de += DE + ", ".join(f"{ident} {mm:.2f}".replace(".", ",") + " mm" for ident, mm in sorted(pens.items())) + "."
    if en != text["en"]:
        doc.replace(path, {"en": en, "de": de}, "pens")
doc.write(sys.argv[2])
for line in doc.log:
    print(line)
