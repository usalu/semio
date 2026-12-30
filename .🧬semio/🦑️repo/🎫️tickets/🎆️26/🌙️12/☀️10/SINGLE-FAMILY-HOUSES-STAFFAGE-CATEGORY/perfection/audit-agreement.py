#!/usr/bin/env python3
"""📏 Read-only measurement audit of the single-family house staffage assets, stdlib only."""
import collections
import json
import os

CATALOG = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses"
OUT = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/perfection"
ASSET = "🔣️.json"
USES = ("living", "dining", "kitchen", "bedroom", "study")
OPEN_KINDS = ("window", "sliding", "door")
PLAN_SCALES = ("50", "100", "200")
TITLE_MAX = 28


def load():
    """📂 Load the asset block of every house folder in the catalog."""
    houses = []
    for name in sorted(os.listdir(CATALOG)):
        path = os.path.join(CATALOG, name, ASSET)
        if os.path.isfile(path):
            with open(path, encoding="utf-8") as fh:
                houses.append(json.load(fh)["asset"])
    if len(houses) != 8:
        raise SystemExit(f"expected 8 houses, found {len(houses)}")
    return houses


def stairs(a):
    """🪜 Storey level differences against stair risers, rise and going."""
    b = a["building"]
    levels = {s["id"]: s["floorLevelM"] for s in b["storeys"]}
    found = b.get("stairs", [])
    rows = []
    for s in found:
        f, t = s["from"]["storey"], s["to"]["storey"]
        diff = levels[t] - levels[f]
        total = s["risers"] * s["riseM"]
        r, g = s["riseM"], s["goingM"]
        bad = []
        if abs(total - diff) > 0.005:
            bad.append("level")
        if r > 0.18:
            bad.append("rise")
        if g < 0.26:
            bad.append("going")
        if not 0.60 <= 2 * r + g <= 0.65:
            bad.append("2R+G")
        rows.append([s["id"], f"{f} to {t}", f"{diff:.4f}", f"{total:.4f}", f"{abs(total - diff) * 1000:.1f}", f"{r:.4f}", f"{g:.2f}", f"{2 * r + g:.4f}", ", ".join(bad) or "ok"])
    linked = {frozenset((s["from"]["storey"], s["to"]["storey"])) for s in found}
    order = sorted(levels, key=levels.get)
    gaps = [f"{lo} to {up}" for lo, up in zip(order, order[1:]) if frozenset((lo, up)) not in linked]
    return rows, gaps


def drawings(a):
    """🖼️ Required drawings per scale, and every drawing title against the 28 character limit."""
    reps = a["representations"]
    storeys = [s["id"] for s in a["building"]["storeys"]]
    rows, bad_scales, long = [], [], []
    for sc in sorted(reps, key=int):
        d = reps[sc]["drawings"]
        k = collections.Counter(x["kind"] for x in d)
        plans = collections.Counter(x["storey"] for x in d if x["kind"] == "floor-plan")
        for x in d:
            for lang in ("en", "de"):
                if len(x["title"][lang]) > TITLE_MAX:
                    long.append(f"{sc} {x['id']} {lang} {len(x['title'][lang])}")
        bad = []
        if sc in PLAN_SCALES:
            if not (all(plans[s] == 1 for s in storeys) and sum(plans.values()) == len(storeys)):
                bad.append("floor plans")
            if k["roof-plan"] != 1:
                bad.append("roof plan")
            if k["section"] < 2:
                bad.append("sections")
            if k["elevation"] != 4:
                bad.append("elevations")
            cells = [sc, f"{sum(plans.values())} (storeys {len(storeys)})", str(k["roof-plan"]), str(k["section"]), str(k["elevation"]), "-"]
        else:
            if k["site-plan"] != 1:
                bad.append("site plan")
            cells = [sc, f"{sum(plans.values())} (info)", str(k["roof-plan"]), str(k["section"]), str(k["elevation"]), str(k["site-plan"])]
        if bad:
            bad_scales.append(f"{sc}: {', '.join(bad)}")
        rows.append(cells + [str(len(d)), ", ".join(bad) or "ok"])
    return rows, bad_scales, long


def materials(houses):
    """🎨 Materials without colour, and colour differences of the same material id across houses."""
    missing = []
    seen = collections.defaultdict(lambda: collections.defaultdict(list))
    for a in houses:
        for m in a["materials"]:
            if not m.get("colour"):
                missing.append((a["id"], m["id"]))
            seen[m["id"]][m.get("colour")].append(a["id"])
    diffs = {mid: c for mid, c in seen.items() if len(c) > 1}
    return missing, diffs


def mass(a):
    """⚖️ Mass per gross floor area against the 1200 to 3500 kg per square metre band."""
    gfa = a["building"]["grossFloorAreaM2"]
    kg = a["dimensions"]["massKg"]
    ratio = kg / gfa
    return kg, gfa, ratio, not 1200 <= ratio <= 3500


def bedrooms(a):
    """🛏️ Every storey with a bedroom needs a bathroom that is not ensuiteOf."""
    rows = []
    for s in a["building"]["storeys"]:
        rooms = s["layout"]["rooms"]
        beds = [r["id"] for r in rooms if r["use"] == "bedroom"]
        if not beds:
            continue
        baths = [r["id"] for r in rooms if r["use"] == "bathroom" and not r.get("ensuiteOf")]
        ensuite = [r["id"] for r in rooms if r["use"] == "bathroom" and r.get("ensuiteOf")]
        rows.append([s["id"], ", ".join(beds), ", ".join(baths) or "none", ", ".join(ensuite) or "-", "ok" if baths else "no non-ensuite bathroom"])
    return rows


def opens(o, rid, lenient):
    """🚪 Whether an opening serves the room: a window, sliding door or door to outside (lenient: any window)."""
    if rid not in o["between"] or o["kind"] not in OPEN_KINDS:
        return False
    return (lenient and o["kind"] == "window") or "outside" in o["between"]


def rooms(a):
    """🪟 Rooms of use living, dining, kitchen, bedroom, study need an opening to outside or a passage to such a room."""
    rows = []
    for s in a["building"]["storeys"]:
        layout = s["layout"]
        use = {r["id"]: r["use"] for r in layout["rooms"]}
        ops = layout.get("openings", [])
        strict = {rid: any(opens(o, rid, False) for o in ops) for rid in use}
        lenient = {rid: any(opens(o, rid, True) for o in ops) for rid in use}
        for rid, u in use.items():
            if u not in USES:
                continue
            via = None
            for o in ops:
                if o["kind"] == "passage" and rid in o["between"]:
                    for x in o["between"]:
                        if x != rid and use.get(x) in USES and strict.get(x) and via is None:
                            via = x
            ok = strict[rid] or via is not None
            rows.append([s["id"], rid, u, "yes" if strict[rid] else "no", via or "-", "yes" if lenient[rid] else "no", "ok" if ok else "no opening or passage"])
    return rows


def table(headers, rows):
    """📋 Markdown table from headers and rows."""
    out = ["| " + " | ".join(headers) + " |", "|" + "---|" * len(headers)]
    out += ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]
    return out


def main():
    """🧾 Run every measurement, write the markdown table and print it."""
    houses = load()
    dev = {a["id"]: [] for a in houses}
    md = ["# 📏 Audit agreement: single-family house staffage", "",
          "Read-only measurement by `audit-agreement.py` (stdlib only) over the `asset` block of each house's asset file in the catalog. Every figure is computed from the files.", ""]

    md += ["## 1. Storey levels against stairs", ""]
    st_rows = []
    for a in houses:
        rows, gaps = stairs(a)
        for r in rows:
            st_rows.append([a["id"]] + r)
            if r[-1] != "ok":
                dev[a["id"]].append(f"stair {r[0]} fails {r[-1]}")
        for g in gaps:
            dev[a["id"]].append(f"no stair for storey pair {g}")
        if not rows and len(a["building"]["storeys"]) > 1:
            st_rows.append([a["id"], "no stairs", "-", "-", "-", "-", "-", "-", "-", "missing"])
        if not rows and len(a["building"]["storeys"]) == 1:
            st_rows.append([a["id"], "single storey, no stair needed", "-", "-", "-", "-", "-", "-", "-", "n/a"])
    md += table(["house", "stair", "storeys", "level diff m", "risers x rise m", "delta mm", "rise m", "going m", "2R+G m", "verdict"], st_rows) + [""]

    md += ["## 2. Required drawings and title lengths", ""]
    for a in houses:
        rows, bad_scales, long = drawings(a)
        md += [f"### {a['id']}", ""]
        md += table(["scale", "floor plans", "roof plans", "sections", "elevations", "site plans", "all drawings", "verdict"], rows) + [""]
        for b in bad_scales:
            dev[a["id"]].append(f"drawings {b}")
        for t in long:
            dev[a["id"]].append(f"drawing title over {TITLE_MAX} chars: {t}")
        longest = max((len(x["title"][lang]) for sc in a["representations"] for x in a["representations"][sc]["drawings"] for lang in ("en", "de")), default=0)
        md += [f"Longest drawing title: {longest} characters. Titles over {TITLE_MAX}: {len(long)}.", ""]

    md += ["## 3. Materials and colours", ""]
    missing, diffs = materials(houses)
    md += [f"Materials without colour: {len(missing)}." + (" " + ", ".join(f"{h}/{m}" for h, m in missing) if missing else ""), ""]
    for h, m in missing:
        dev[h].append(f"material {m} without colour")
    md += table(["material id", "colour", "houses"], [[mid, col, ", ".join(hs)] for mid, c in sorted(diffs.items()) for col, hs in c.items()]) + [""]
    md += [f"Material ids with differing colours: {len(diffs)}."] + [""]
    for mid, c in diffs.items():
        for hs in c.values():
            for h in hs:
                dev[h].append(f"material {mid} colour differs across houses")

    md += ["## 4. Mass per gross floor area", ""]
    m_rows = []
    for a in houses:
        kg, gfa, ratio, flag = mass(a)
        m_rows.append([a["id"], f"{kg:.1f}", f"{gfa:.2f}", f"{ratio:.1f}", "outside 1200-3500" if flag else "ok"])
        if flag:
            dev[a["id"]].append(f"mass per area {ratio:.1f} kg/m2 outside 1200-3500")
    md += table(["house", "massKg", "grossFloorAreaM2", "kg per m2", "verdict"], m_rows) + [""]

    md += ["## 5. Bedrooms, bathrooms and openings", "", "### 5a. Storeys with a bedroom", ""]
    bed_rows = [[a["id"]] + r for a in houses for r in bedrooms(a)]
    for r in bed_rows:
        if r[-1] != "ok":
            dev[r[0]].append(f"storey {r[1]}: {r[-1]}")
    md += table(["house", "storey", "bedrooms", "non-ensuite bathrooms", "ensuite bathrooms", "verdict"], bed_rows) + [""]
    md += ["### 5b. Rooms of use living, dining, kitchen, bedroom, study", ""]
    rm_rows = [[a["id"]] + r for a in houses for r in rooms(a)]
    for a in houses:
        for r in rooms(a):
            if r[-1] != "ok":
                dev[a["id"]].append(f"room {r[1]} on {r[0]} ({r[2]}): no window, sliding or outside door, or passage")
    md += table(["house", "storey", "room", "use", "direct outside opening", "passage to such room", "lenient window count", "verdict"], rm_rows) + [""]

    md += ["## Deviations per house", ""]
    for a in houses:
        items = dev[a["id"]]
        md += [f"- {a['id']}: {len(items)} deviation(s)" + (": " + "; ".join(items) if items else "")]
    md += [""]

    text = "\n".join(md)
    with open(os.path.join(OUT, "audit-agreement.md"), "w", encoding="utf-8") as fh:
        fh.write(text)
    print(text)


if __name__ == "__main__":
    main()
