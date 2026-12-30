"""🐍️ EN 1998's contribution to the norm reference implementation — the four things that are
genuinely per-standard, and nothing else.

The second producer this case's differential comparison needs is
`semio_norm_vocabulary`, the ONE independent Python implementation of the norm mutation vocabulary,
imported here rather than copied. Its module docstring carries the survey that established no
third-party library reads or writes `s.norm.*`, the two committed documents it was written from, and
the honest boundary on the `.dsl.semio` carrier. This file adds no verb, no addressing rule and no
carrier rule for the shared vocabulary: that part below is DATA read off this subset's own committed
catalog, its own committed specification vectors and its own committed example document. The one
exception is `EVIDENCE`: the six tank shell evidence events speak the EN 1998-4 assessment's own verbs
(open, withdraw, document, record), which the shared derivation rules do not define, so their reading
is written here, from the events' contract and not from the Rust.

Stating it this way is the point. The fifteen norm adapters used to hold fifteen byte-identical
copies of that engine, which made the reference surface read as fifteen independent implementations
when it was one. One import says what fifteen copies concealed — a shared bug here agrees with itself
in all fifteen cases, and that is now visible instead of pretended.
"""

from __future__ import annotations

# region 🔖️Imports
import copy
import json
from importlib import import_module
from pathlib import Path

_vocabulary = import_module("🐍️")
Subset = _vocabulary.Subset
build_adapter = _vocabulary.build_adapter
Refused = _vocabulary.Refused
Outcome = _vocabulary.Outcome

# endregion 🔖️Imports


# region 🔖️Vocabulary
#: 📇️ This subset's committed `en1998-1-any` catalog, read where the subset keeps it.
CATALOG = next(entry for entry in json.loads((Path(__file__).resolve().parents[2] / "🔮️oracles" / "🔣️.json").read_text(encoding="utf-8"))["mutationCatalogs"] if entry["id"] == "en1998-1-any")

#: 🏷️ Every kind the catalog declares, in catalog order.
KINDS = CATALOG["kinds"]

#: 🧫️ The committed specification vectors: each kind's `apply` vector as (triad directory, fixture), and each further row
#: `<kind>-<slug>` as (kind, triad directory, fixture).
VECTORS = {
    row["id"] if row["id"] != "apply" else vector["mutationId"]: (vector["mutationDirectoryName"], row["directoryName"]) if row["id"] == "apply" else (vector["mutationId"], vector["mutationDirectoryName"], row["directoryName"])
    for vector in CATALOG["vectors"]
    for row in vector["scenarios"]
}

#: 🗣️ The real committed EN 1998 document, read where the domain already keeps it.
DSL_ASSET = "asset://🏢️seismic-rc-frame/🏢️seismic-rc-frame/🗣️.dsl.semio"

#: ✉️ The envelope token that artifact's text preamble must carry.
ENVELOPE = "norm.en1998.dsl"
# endregion 🔖️Vocabulary


# region 🔖️Evidence
#: 📐️ The scopes an assessment may document.
SCOPES = ("unconfirmed", "cylindrical-steel")

#: 🧱️ The fabrication qualities a course may document.
QUALITIES = ("unconfirmed", "normal", "quality", "very-high")

#: 🔢️ The course values that may be zero but not negative.
FLOORED = ("bottomM", "radiusM", "thicknessM", "modulusPa", "yieldPa", "minPressurePa", "maxPressurePa", "elasticDemandPa", "plasticDemandPa")

#: 📋️ The collection the evidence events edit.
ASSESSMENTS = "tankShellAssessments"


def located(rows, identity):
    """🎯️ The position of the row `identity` names, or the missing-target refusal."""
    at = next((at for at, row in enumerate(rows) if row["id"] == identity), None)
    if at is None:
        raise Refused("no row %r" % identity, "mutation.target-missing")
    return at


def evident(holds, reason):
    """🧾️ Refuses evidence that does not hold."""
    if not holds:
        raise Refused(reason, "mutation.invariant")


def landing(index, rows):
    """📍️ The position an optional index lands on: absent appends, past the end clamps."""
    return len(rows) if index is None else min(index, len(rows))


def documented_basis(record):
    """📐️ Whether a record names a tank, a known scope and a positive height."""
    return bool(record["tankId"].strip()) and record["scope"] in SCOPES and record["heightM"] > 0


def documented_course(section):
    """🧱️ Whether a course has an identity, a known quality, a top above zero and no negative value."""
    return bool(section["id"].strip()) and section["quality"] in QUALITIES and section["topM"] > 0 and all(section[name] >= 0 for name in FLOORED)


def open_assessment(document, given):
    """🛢️ Opens an assessment without sections; its inverse withdraws it."""
    rows, fresh = document[ASSESSMENTS], given["assessment"]
    if any(row["id"] == fresh["id"] for row in rows):
        raise Refused("assessment %r exists" % fresh["id"], "mutation.duplicate-id")
    evident(fresh["id"].strip() and not fresh["sections"] and documented_basis(fresh), "an empty documented assessment is required")
    rows.insert(landing(given.get("index"), rows), copy.deepcopy(fresh))
    return [("withdraw-tank-shell-assessment", {"assessmentId": fresh["id"]})]


def withdraw_assessment(document, given):
    """🛢️ Withdraws an assessment; its inverse opens it again and documents each section in order."""
    rows = document[ASSESSMENTS]
    at = located(rows, given["assessmentId"])
    old = rows.pop(at)
    documented = [("document-tank-shell-section", {"assessmentId": old["id"], "index": index, "section": section}) for index, section in enumerate(old["sections"])]
    return [("open-tank-shell-assessment", {"index": at, "assessment": {**old, "sections": []}}), *documented]


def document_section(document, given):
    """🧱️ Documents a section, replacing the one with the same id in place."""
    owner, fresh = document[ASSESSMENTS][located(document[ASSESSMENTS], given["assessmentId"])], given["section"]
    evident(documented_course(fresh), "an identified course within its limits is required")
    sections = owner["sections"]
    at = next((at for at, row in enumerate(sections) if row["id"] == fresh["id"]), None)
    if at is None:
        sections.insert(landing(given.get("index"), sections), copy.deepcopy(fresh))
        return [("withdraw-tank-shell-section", {"assessmentId": owner["id"], "sectionId": fresh["id"]})]
    old, sections[at] = sections[at], copy.deepcopy(fresh)
    return [("document-tank-shell-section", {"assessmentId": owner["id"], "index": at, "section": old})]


def withdraw_section(document, given):
    """🧱️ Withdraws a section; its inverse documents it at its old position."""
    owner = document[ASSESSMENTS][located(document[ASSESSMENTS], given["assessmentId"])]
    at = located(owner["sections"], given["sectionId"])
    return [("document-tank-shell-section", {"assessmentId": owner["id"], "index": at, "section": owner["sections"].pop(at)})]


def record_basis(document, given):
    """📐️ Records the tank, scope and height an assessment rests on."""
    owner = document[ASSESSMENTS][located(document[ASSESSMENTS], given["assessmentId"])]
    evident(documented_basis(given), "a tank identity and a documented scope are required")
    old = {name: owner[name] for name in ("tankId", "scope", "heightM")}
    owner.update({name: given[name] for name in old})
    return [("record-tank-shell-basis", {"assessmentId": owner["id"], **old})]


def record_roster_evidence(document, given):
    """📄️ Records the source of the course roster."""
    owner = document[ASSESSMENTS][located(document[ASSESSMENTS], given["assessmentId"])]
    old, owner["rosterSource"] = owner["rosterSource"], given["source"]
    return [("record-tank-shell-roster-evidence", {"assessmentId": owner["id"], "source": old})]


#: 🛢️ The tank shell evidence events: each edits the document in place and returns its inverse steps.
EVIDENCE = {
    "open-tank-shell-assessment": open_assessment,
    "withdraw-tank-shell-assessment": withdraw_assessment,
    "document-tank-shell-section": document_section,
    "withdraw-tank-shell-section": withdraw_section,
    "record-tank-shell-basis": record_basis,
    "record-tank-shell-roster-evidence": record_roster_evidence,
}


def evidence_mutate(subset, row):
    """🎯️ Applies one evidence vector and asserts in role that it reaches the committed after-snapshot under the committed outcome."""

    def handler(ctx):
        base, wire, expected, outcome = _vocabulary.vector(subset, ctx, row)
        current, raised = copy.deepcopy(base), None
        try:
            EVIDENCE[subset.rows[row]](current, _vocabulary.unwrap(wire)[1])
        except Refused as refusal:
            current, raised = copy.deepcopy(base), refusal.code
        got = {"status": "applied"} if raised is None else {"status": "rejected", "code": raised}
        if got != {key: outcome[key] for key in ("status", "code") if key in outcome}:
            raise AssertionError("mutate-%s: committed outcome %r, this implementation %r" % (row, outcome, got))
        _vocabulary.conforms("mutate-" + row, current, expected, "the document does not match the committed after-snapshot")
        (_vocabulary.observable if raised is None else _vocabulary.untouched)(row, current, base)
        return Outcome(current, raw=json.dumps(current, sort_keys=True).encode("utf-8"))

    return handler


def evidence_inverse(subset, kind):
    """↩️ Applies one evidence event and its inverse steps and asserts that they restore the before-snapshot."""

    def handler(ctx):
        base, wire, _expected, _outcome = _vocabulary.vector(subset, ctx, kind)
        mutated = copy.deepcopy(base)
        steps = EVIDENCE[kind](mutated, _vocabulary.unwrap(wire)[1])
        restored = copy.deepcopy(mutated)
        for step, given in steps:
            EVIDENCE[step](restored, given)
        _vocabulary.restores(kind, restored, base)
        projection = {"mutated": mutated, "restored": restored}
        return Outcome(projection, raw=json.dumps(projection, sort_keys=True).encode("utf-8"))

    return handler
# endregion 🔖️Evidence


# region 🔖️Registration
def adapter():
    """🧭️ Registration is by FULL expanded scenario id, so this mirrors the feature's `Examples` tables
    exactly. Oracle role only: registering these handlers as subjects as well would make the reference
    its own subject and manufacture a guaranteed-green self-comparison."""
    whole = Subset("EN 1998", KINDS, VECTORS, DSL_ASSET, ENVELOPE)
    evidence = [row for row in VECTORS if whole.rows[row] in EVIDENCE]
    built = build_adapter(Subset("EN 1998", [kind for kind in KINDS if kind not in EVIDENCE], {row: vector for row, vector in VECTORS.items() if row not in evidence}, DSL_ASSET, ENVELOPE))
    for row in evidence:
        built = built.oracle("mutate-" + row, evidence_mutate(whole, row))
    for kind in EVIDENCE:
        built = built.oracle("inverse-" + kind, evidence_inverse(whole, kind))
    return built
# endregion 🔖️Registration
