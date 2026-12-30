"""📜️ The registry entries every EN 1990 check rests on and the status rule they impose, for the row oracles: a check that passes or warns while it cites an entry that is unverified for the annex of the document is `unverifiedBasis`; a fail stays a fail. Written from the clause tables and the registry (`⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json`), standard library only."""

import functools
import json
import pathlib
import re

TRAFFIC = {"road_": "road", "footbridge_": "road", "rail_": "rail"}


@functools.lru_cache(maxsize=None)
def entries():
    """📖️ The registry by id."""
    path = next(parent / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json" for parent in pathlib.Path(__file__).resolve().parents if (parent / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json").is_file())
    return {entry["id"]: entry for entry in json.loads(path.read_text(encoding="utf8"))["entries"]}


def verified(name, annex):
    """🛡️ Whether the entry is verified for the annex; an unknown id is an error, never a silent pass."""
    entry = entries()[name]
    return entry.get("annexStatus", {}).get("naDe" if annex == "De" else "en", entry)["status"] == "verified"


def settle(status, cites, annex):
    """⚖️ The status a check reports once its citations are taken into account."""
    return "unverifiedBasis" if status in ("pass", "warning") and not all([verified(name, annex) for name in cites]) else status


def categories(doc, category):
    """📊️ The psi category of every variable action of the document (`category` maps a name and an altitude to the table key)."""
    return [category(variable["category"], doc["altitudeM"]) for variable in doc["variables"]]


def psi_notes(doc):
    """🗒️ The annex notes on bridge temperature (NA-DE) and footbridge loads the serviceability and ultimate checks rest on."""
    names = {variable["category"] for variable in doc["variables"]}
    return ["ndp.en1990.e90-25.1"] * (doc["annex"] == "De" and "temperature_bridge" in names) + ["ndp.en1990.e90-25.2"] * bool(names & {"footbridge_crowd", "footbridge_service"})


def combination(doc, equation, family, category):
    """🧮️ The factors of one combination: gamma_G and K_FI, gamma_P with prestress, gamma_Q and psi of each variable action, xi of Eq. 6.10b, the wind and temperature rule of bridges."""
    bridge = doc["structureKind"] != "building"
    group = "A2" if bridge else "A1"
    names = [f"ndp.en1990.gG_sup.{family}.{group}", f"ndp.en1990.gG_inf.{family}.{group}", f"ndp.en1990.kfi.{doc['reliabilityClass'][2:]}"]
    names += ["ndp.en1990.a2.wind_thermal.simultaneous"] * bridge + [f"ndp.en1990.xi.str.{group}"] * (equation == "6.10b")
    if equation.startswith("6.10") and any(permanent["kind"] == "prestress" for permanent in doc["permanents"]):
        names += ["ndp.en1990.gP_sup", "ndp.en1990.gP_inf"]
    for key in categories(doc, category):
        kind = next((kind for prefix, kind in TRAFFIC.items() if key.startswith(prefix)), "other")
        names += [f"ndp.en1990.gQ.{kind}.{family}.A2" if bridge else f"ndp.en1990.gQ.{family}.A1", *(f"ndp.en1990.psi.{key}.{index}" for index in range(3))]
    return names


def fractiles(doc, tail):
    """🧪️ The columns of Table D1 (or D2 for the direct design value) a series rests on: the column of its number of tests or the two around it; the evaluation of pairs also takes the last column. The notice on fewer than three tests rests on none."""
    series = next(row for row in doc["testSeries"] if tail in (row["id"], *(f"{row['id']}.{name}" for name in ("direct", "standard", "sample"))))
    part, known = tail.removeprefix(series["id"]), series["variationKnown"] > 0
    if part == ".sample":
        return []
    count = sum(1 for pair in series["pairs"].split(";") if pair.strip()) if part == ".standard" else series["sampleSize"]
    if count < (1 if known and part != ".standard" else 3):
        return []
    table = "k-d-n.v-known" if part == ".direct" else "k-n.v-known" if known and part != ".standard" else "k-n.v-unknown"
    columns = (1, 2, 3, 4, 5, 6, 8, 10, 20, 30)
    used = {count} if count in columns else {max(n for n in columns if n < count), next((n for n in columns if n > count), "inf")}
    return [f"ndp.en1990.annex-d.{table}.n-{n}" for n in used | ({"inf"} if part == ".standard" else set())]


def cited(doc, check, category):
    """🔖️ The registry entries the check `check` of the document rests on; empty for a check that compares declared values or fixed tables only."""
    head, _, tail = check.removeprefix("en1990.").partition(".")
    equation = next(iter(re.findall(r"\.(6\.\d+[ab]?)(?=\.|$)", check)), "6.10")
    ultimate = psi_notes(doc) + ["ndp.en1990.e90-16.1"] * (doc["annex"] == "De")
    if head == "geo" and tail.removesuffix(".min").endswith(".set-c"):
        return combination(doc, "6.10", "geo", category) + psi_notes(doc)
    if head in ("str", "geo"):
        return combination(doc, equation, "str", category) + ultimate
    if head == "equ" or tail.startswith("transient.") and tail.removesuffix(".min").endswith((".equ", ".equ-stab")):
        return combination(doc, "6.10", "equ", category) + psi_notes(doc) + ["ndp.en1990.e90-26.1"] * (doc["structureKind"] != "building")
    if head == "6" or tail.startswith("transient."):
        return combination(doc, equation, "str", category)
    if head == "sls":
        return combination(doc, equation, "str", category) + psi_notes(doc)
    if head == "fat" and not tail.startswith("damage."):
        return combination(doc, "6.15b", "str", category)
    if head == "fat":
        return [f"ndp.en1993.1-9.{name}" for name in ("sn.m-1", "sn.m-2", "sn.n-c", "sn.n-d", "sn.n-l", "gamma-ff")]
    if head == "a14":
        return ["ndp.en1990.e90-24.2" if tail.startswith("vibration.") else "ndp.en1990.e90-24.1"]
    if head == "a2" and tail.startswith("deflection.") and doc["structureKind"] == "railBridge":
        return ["ndp.en1990.a2.rail.deflection.ratio"] * any(member["span"] > 0 and tail == f"deflection.{member['id']}.{sls['id']}" for member in doc["members"] for sls in doc["bridgeSls"])
    if head == "a2" and tail.startswith(("acceleration.", "twist.")) and doc["structureKind"] == "railBridge":
        key = tail.partition(".")[0]
        sls = next(sls for sls in doc["bridgeSls"] if tail == f"{key}.{sls['memberId']}.{sls['id']}")
        if key == "acceleration":
            return ["ndp.en1990.a2.rail.acc_ballast" if sls["ballastDepth"] > 0 else "ndp.en1990.a2.rail.acc_slab"] * (sls["deckAccelerationLimit"] > 0)
        band = "twist_120" if sls["lineSpeed"] <= 120 else "twist_200" if sls["lineSpeed"] <= 200 else "twist_max"
        return [f"ndp.en1990.a2.rail.{name}" for name in (band, "twist_speed_1", "twist_speed_2")] * (min(sls["deckTwistLimit"], sls["lineSpeed"], sls["trackGauge"]) > 0)
    if head == "a2" and tail.startswith("traffic-group."):
        row = next(row for row in doc["trafficGroups"] if row["id"] == tail.removeprefix("traffic-group."))
        variable = next(variable for variable in doc["variables"] if variable["id"] == row["variableId"])
        return [f"ndp.en1990.a2.group.{row['group'].lower()}.{variable['category']}"]
    if check == "en1990.annex-c.beta" or tail.startswith("form."):
        rc = doc["reliabilityClass"][2:]
        return ["ndp.en1990.e90-28.1", f"ndp.en1990.beta1.{rc}", f"ndp.en1990.beta50.{rc}"]
    if head == "annex-c" and tail.startswith("alpha."):
        analysis = next(row for row in doc["reliabilityAnalyses"] if row["id"] == tail.removeprefix("alpha."))
        inside = 0.16 < analysis["actionSd"] / analysis["resistanceSd"] < 7.6
        return [f"ndp.en1990.form.{name}" for name in ("ratio_lo", "ratio_hi", *(("alpha_r", "alpha_e") if inside else ("alpha_dominant", "alpha_other")))]
    if check == "en1990.table-2.1.design-working-life":
        return [f"ndp.en1990.working-life.category-{doc['designWorkingLifeCategory']}.{side}" for side in ("min", "max")]
    if check == "en1990.a2.working-life":
        return ["ndp.en1990.a2.working-life"]
    if check in ("en1990.annex-b.dsl", "en1990.annex-b.il"):
        return [f"ndp.en1990.{head}.{tail}.rc{doc['reliabilityClass'][2:]}"]
    if check == "en1990.annex-b.rc-vs-cc":
        return [f"ndp.en1990.annex-b.rc-of-cc.rc{doc['consequenceClass']}"]
    if head == "annex-d":
        return fractiles(doc, tail)
    if head == "e12":
        return ["ndp.en1993.1-1.alpha-cr-first-order.elastic", "ndp.en1993.1-1.alpha-cr-first-order.plastic"]
    if head == "override":
        row = next(row for row in doc["factorOverrides"] if row["id"] == tail)
        return [f"ndp.en1990.a1.override.{'psi' if row['factor'].startswith('psi') else row['factor']}.allowed"]
    return []
