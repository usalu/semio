import importlib.util, json, pathlib, re, sys
HERE = pathlib.Path(__file__).resolve().parent
REGISTRY = HERE.parent.parent / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json"
MARKERS = re.compile(r"contradict|differs|disagree|should be|TODO|FIXME|\?", re.IGNORECASE)
AS_WRITTEN = re.compile(r"(?:\(spec value used\)|as used by the artifact):?")
PRODUCT_STANDARDS = {"EN 1995": ("EN 338", "EN 14080", "EN 14374", "EN 16351"), "EN 1997": ("DIN 1054",), "DIN V 18599": ("GModG",)}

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

ADMISSION = re.compile(r"assum|no norm value|semio", re.IGNORECASE)
SOURCES = HERE.parent / "🧫️fixtures" / "🔖️ndp-source" / "🔣️.json"

def unsourced(rows):
    """📚️ The rows whose source is not exactly one of a norm source and an own assumption, whose norm source admits it is none, or whose assumption is verified."""
    bad = []
    for x in rows:
        source = x["source"]
        verified = "verified" in [x["status"], *(side["status"] for side in x.get("annexStatus", {}).values())]
        if set(source) == {"basis", "reason"}:
            if source["basis"] != "ownAssumption" or set(source["reason"]) != {"en", "de"} or not all(t.strip() for t in source["reason"].values()) or verified:
                bad.append(x["id"])
        elif set(source) != {"document", "edition", "locator"} or not source["document"].strip() or ADMISSION.search(source["document"]):
            bad.append(x["id"])
    return bad

def foreign_sources(rows):
    bad = []
    for x in rows:
        if "document" not in x["source"]:
            continue
        number = x["code"].replace("EN ", "", 1) if re.fullmatch(r"EN \d+", x["code"]) else x["code"]
        document = x["source"]["document"]
        own = re.search(rf"(?<!\d){re.escape(number)}(?!\d)", document) or document.startswith(PRODUCT_STANDARDS.get(x["code"], ("\0",)))
        family = re.sub(r"[ -]", "", x["code"].replace("DIN V ", "DIN ")).lower() if not re.fullmatch(r"EN \d+", x["code"]) else "en" + number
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
    assert not unsourced(rows), f"rows without exactly one of a norm source and an own assumption: {unsourced(rows)[:10]}"
    for case in json.loads(SOURCES.read_text(encoding="utf-8"))["cases"]:
        row = dict(rows[0], id="ndp.en1990.case", code="EN 1990", **case["row"])
        assert bool(unsourced([row]) or foreign_sources([row])) != case["valid"], case["id"]
    foreign = foreign_sources(rows)
    assert not foreign, f"rows citing a document outside their code family: {foreign[:10]} ({len(foreign)})"
    wrong = [dict(rows[0], code="EN 1998", id="ndp.en1998.x", source={"document": "DIN EN 1997-1/NA:2023-11"})]
    assert len(foreign_sources(wrong)) == 1


def codegen():
    """🏭️ The table codegen next to the registry."""
    spec = importlib.util.spec_from_file_location("ndp_codegen", REGISTRY.parent / "🏭️codegen" / "🐍️.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

def crate_changes(generator, rows):
    """📦️ The table crates a codegen run over `rows` would add and delete, and where the facade manifest and the norm artifacts disagree with them."""
    out = REGISTRY.parent / "🗃️table.rs"
    planned = {p.parent.name for p in generator.plan(rows, out) if p.name == "🦀️.rs"}
    committed = {p.parent.name for p in out.with_suffix("").glob("*/🦀️.rs")}
    manifest = (REGISTRY.parent / "📦️packages" / "🦀️rust" / "Cargo.toml").read_text(encoding="utf-8")
    linked = set(re.findall(r"^semio-s-plugin-norm-ndp-(?!model\b)([a-z0-9-]+)\s*=", manifest, re.MULTILINE))
    artifacts = {json.loads(p.read_text(encoding="utf-8"))["artifact"] for p in (REGISTRY.parents[3] / "🗿️artifacts").glob("*/📜️artifact-definition.json")}
    return {"added": sorted(planned - committed), "deleted": sorted(committed - planned), "unlinked": sorted(planned ^ linked), "foreign": sorted(planned - artifacts)}

def import_differences(generator, rows):
    """🧶️ The planned table crates whose imported row constructors are not exactly the ones their rows call."""
    wrong = {}
    for path, text in generator.plan(rows, REGISTRY.parent / "🗃️table.rs").items():
        imported = re.search(r"^use semio_s_plugin_norm_ndp_model::\{(.*)\};$", text, re.MULTILINE)
        if not imported:
            continue
        names, called = set(imported.group(1).split(", ")) - {"NdpEntry"}, set(re.findall(r"^    ([a-z_]+)\(", text, re.MULTILINE))
        if names != called:
            wrong[path.parent.name] = sorted(names ^ called)
    return wrong

def crates(ctx):
    generator, rows = codegen(), entries()
    assert not any(crate_changes(generator, rows).values()), f"the codegen would add, delete or rename a registry crate: {crate_changes(generator, rows)}"
    assert crate_changes(generator, [x for x in rows if x["code"] != "EN 1999"])["deleted"] == ["en1999"]
    assert not import_differences(generator, rows), f"a table crate imports a constructor it does not call: {import_differences(generator, rows)}"
    try:
        generator.tables([dict(rows[0], code="EN 9999")])
    except SystemExit:
        return
    raise AssertionError("a code no table holds must be refused")


LAWS = {"ndp-registry-law-notes": notes, "ndp-registry-law-sources": sources, "ndp-registry-law-crates": crates}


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
