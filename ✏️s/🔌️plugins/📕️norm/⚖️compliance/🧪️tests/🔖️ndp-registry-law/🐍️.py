import json, pathlib, re, sys
HERE = pathlib.Path(__file__).resolve().parent
REGISTRY = HERE.parent.parent / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json"
MARKERS = re.compile(r"contradict|differs|disagree|should be|TODO|FIXME|\?", re.IGNORECASE)
AS_WRITTEN = re.compile(r"(?:\(spec value used\)|as used by the artifact):?")
PRODUCT_STANDARDS = {"EN 1995": ("EN 338", "EN 14080", "EN 14374", "EN 16351"), "EN 1997": ("DIN 1054",)}

def entries():
    return json.loads(REGISTRY.read_text(encoding="utf-8"))["entries"]

def contradicting_notes(rows):
    bad = []
    for x in rows:
        if x["status"] != "verified":
            continue
        for field in ("specRef", "asWritten", "evidence"):
            if MARKERS.search(x[field]):
                bad.append((x["id"], field))
        numbers = re.findall(r"-?\d+(?:\.\d+)?", x["asWritten"].split(" = ")[-1] if " = " in x["asWritten"] else x["asWritten"].rsplit(" ", 1)[-1])
        if AS_WRITTEN.search(x["asWritten"]) and isinstance(x["recommended"], (int, float)) and numbers and float(numbers[-1]) != float(x["recommended"]):
            bad.append((x["id"], "asWritten value"))
    return bad

def foreign_sources(rows):
    bad = []
    for x in rows:
        number = x["code"].replace("EN ", "", 1) if re.fullmatch(r"EN \d+", x["code"]) else x["code"]
        document = x["source"]["document"]
        own = re.search(rf"(?<!\d){re.escape(number)}(?!\d)", document) or document.startswith(PRODUCT_STANDARDS.get(x["code"], ("\0",)))
        family = re.sub(r"[ -]", "", x["code"]).lower() if not re.fullmatch(r"EN \d+", x["code"]) else "en" + number
        if re.sub(r"[ -]", "", x["id"].split(".")[1]) != family or not own:
            bad.append((x["id"], x["code"], document))
    return bad

def notes(ctx):
    rows = entries()
    assert len(rows) > 1000
    bad = contradicting_notes(rows)
    assert not bad, f"verified rows with contradicting notes: {bad[:10]} ({len(bad)})"
    synthetic = [dict(rows[0], status="verified", specRef="contradicts the print")]
    assert contradicting_notes(synthetic) == [(rows[0]["id"], "specRef")]


def sources(ctx):
    rows = entries()
    foreign = foreign_sources(rows)
    assert not foreign, f"rows citing a document outside their code family: {foreign[:10]} ({len(foreign)})"
    wrong = [dict(rows[0], code="EN 1998", id="ndp.en1998.x", source={"document": "DIN EN 1997-1/NA:2023-11"})]
    assert len(foreign_sources(wrong)) == 1


LAWS = {"ndp-registry-law-notes": notes, "ndp-registry-law-sources": sources}


def adapter():
    from semio_repo_test import Adapter, Outcome

    def serve(law):
        def handle(ctx):
            law(ctx)
            return Outcome({"law": ctx.scenario["id"], "violations": 0})

        return handle

    built = Adapter("python")
    for name, law in LAWS.items():
        built = built.subject(name, serve(law))
    return built
