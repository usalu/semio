"""📇️ Adds the EN 338:2016 Table 2 tension classes T14, T22 and T30 (12 properties each, unverified because only a library states them) and the unverified rows of `en1995-registry-rows-2026-12-23.json` (numbers that stand in the EN 1995 code only) to the NDP registry. It edits only the JSON and leaves every other byte; the generator writes the tables afterwards. Usage: en1995-registry-rows.py <repository root> [--preview <path> | --write]; without either it only reports, and a second run changes nothing."""

import json
import pathlib
import sys

from blueprints.codes.eurocode.en_338_2016.chapter_5_classification_of_structural_timber import table_2

NDP = pathlib.Path(sys.argv[1]) / "✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json"
LIBRARY = "blue-prints 0.8.0 blueprints.codes.eurocode.en_338_2016.chapter_5_classification_of_structural_timber.table_2.Table2StrengthClassesSoftwoodTension"
FIELDS = {"fmk": ("f_m_k", "f_m,k"), "ft0k": ("f_t_0_k", "f_t,0,k"), "ft90k": ("f_t_90_k", "f_t,90,k"), "fc0k": ("f_c_0_k", "f_c,0,k"), "fc90k": ("f_c_90_k", "f_c,90,k"), "fvk": ("f_v_k", "f_v,k"), "e0mean": ("e_t_0_mean", "E_t,0,mean"), "e005": ("e_t_0_k", "E_t,0,k"), "e90mean": ("e_t_90_mean", "E_t,90,mean"), "gmean": ("g_mean", "G_mean"), "rhok": ("rho_k", "ρ_k"), "rhomean": ("rho_mean", "ρ_mean")}


def block(entry):
    """🧱️ One entry as the registry writes it."""
    return "\n".join("  " + line for line in json.dumps(entry, ensure_ascii=False, indent=1).split("\n"))


def row(name, key):
    """🌲️ One property of a class, read from the library."""
    field, symbol = FIELDS[key]
    value = float(getattr(table_2.Table2StrengthClassesSoftwoodTension(table_2.SoftwoodStrengthClassTension[name]), field))
    unit = "kg/m3" if key.startswith("rho") else "N/mm2"
    return {"id": f"ndp.en1995.strength.{name.lower()}.{key}", "code": "EN 1995", "part": "", "clause": "Table 2", "symbol": f"{symbol} {name}", "recommended": value, "naDe": value, "unit": unit, "source": {"document": "EN 338:2016 Table 2", "edition": "EN 338:2016", "locator": "Table 2"}, "status": "unverified", "specRef": "tension classes of EN 338, 2026-12-23", "asWritten": f"{symbol} of {name}: {value:g}", "evidence": f"Library only, not read in EN 338 or a publisher's text: {LIBRARY}(SoftwoodStrengthClassTension.{name}).{field} (EN 338:2016 Table 2); library value {value:g} {unit}"}


def main():
    text = NDP.read_text(encoding="utf-8")
    entries = {e["id"]: e for e in json.loads(text)["entries"]}
    new = [r for name in ("T14", "T22", "T30") for r in (row(name, key) for key in FIELDS) if r["id"] not in entries]
    new += [r for r in json.loads(pathlib.Path(__file__).with_name("en1995-registry-rows-2026-12-23.json").read_text(encoding="utf-8"))["buildPause"] if r["id"] not in entries]
    for entry in new:
        after = min(i for i in entries if i > entry["id"])
        anchor = f'  {{\n   "id": "{after}",\n'
        assert text.count(anchor) == 1, after
        text, entries[entry["id"]] = text.replace(anchor, f"{block(entry)},\n{anchor}"), entry
    assert [e["id"] for e in json.loads(text)["entries"]] == sorted(entries)
    if "--preview" in sys.argv:
        pathlib.Path(sys.argv[-1]).write_text(text, encoding="utf-8")
    if "--write" in sys.argv:
        NDP.write_text(text, encoding="utf-8")
    print("written" if "--write" in sys.argv else "dry run:", f"{len(new)} rows added, {len(entries)} entries")


if __name__ == "__main__":
    main()
