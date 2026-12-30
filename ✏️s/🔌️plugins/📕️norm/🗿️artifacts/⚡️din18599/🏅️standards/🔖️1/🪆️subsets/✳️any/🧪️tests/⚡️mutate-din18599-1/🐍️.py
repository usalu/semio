"""🐍️ DIN V 18599's contribution to the norm reference implementation — the four things that are
genuinely per-standard, and nothing else.

The second producer this case's differential comparison needs is `semio_norm_vocabulary`, the ONE
independent Python implementation of the norm mutation vocabulary, imported here rather than copied. Its
module docstring carries the survey that established no third-party library reads or writes `s.norm.*`
and the honest boundary on the `.dsl.semio` carrier. This file adds no verb, no addressing rule and no
carrier rule: everything below is DATA read off this subset's own committed catalog, its own committed
specification vectors and its own committed example document.
"""

from __future__ import annotations

# region 🔖️Imports
import json
from importlib import import_module
from pathlib import Path

_vocabulary = import_module("🐍️")
Subset = _vocabulary.Subset
build_adapter = _vocabulary.build_adapter

# endregion 🔖️Imports


# region 🔖️Vocabulary
#: 🏷️ Every kind of `Din18599Mutation`, in the committed catalog's (declaration) order.
KINDS = [
    "change-building-category",
    "change-attachment",
    "change-use-class",
    "change-method",
    "change-net-floor-area-m2",
    "change-heated-volume-m3",
    "change-geg-qp-factor",
    "change-delta-u-wb",
    "change-automation-class",
    "specify-heating-system",
    "specify-dhw-system",
    "update-ventilation",
    "update-cooling",
    "update-lighting",
    "update-renewables",
    "insert-zone",
    "remove-zone",
    "change-zone-label-en",
    "change-zone-label-de",
    "change-zone-usage-profile",
    "change-zone-fan-schedule",
    "change-zone-occupancy-profile",
    "change-zone-occupants",
    "change-zone-area-m2",
    "change-zone-volume-m3",
    "change-zone-theta-i-heat-c",
    "change-zone-theta-i-cool-c",
    "change-zone-internal-gains-wm2",
    "change-zone-lighting-power-wm2",
    "change-zone-thermal-mass",
    "insert-element",
    "remove-element",
    "change-element-label-en",
    "change-element-label-de",
    "change-element-kind",
    "change-element-zone-id",
    "change-element-area-m2",
    "change-element-orientation-deg",
    "change-element-tilt-deg",
    "change-element-g-value",
    "change-element-fc",
    "change-element-transparent-area-ratio",
    "change-element-adjacency",
    "change-element-u",
    "update-climate",
    "change-thermal-bridge-correction",
    "change-air-treatment-evidence",
    "change-zone-facade-daylight",
    "change-zone-lighting-room-index",
    "change-construction-state",
    "change-stated-zero",
    "remove-stated-zero",
]

#: 🧫️ The committed specification vector each kind is measured on, as (leaf directory, scenario directory), and each
#: further refusal, no-op or clamp vector, keyed by its `<kind>-<slug>` row as (kind, leaf directory, scenario directory).
VECTORS = {
    "change-zone-fan-schedule": ("🌀change-zone-fan-schedule", "✅apply"),
    "change-zone-occupancy-profile": ("🕰change-zone-occupancy-profile", "✅apply"),
    "change-zone-occupancy-profile-clear": ("change-zone-occupancy-profile", "🕰change-zone-occupancy-profile", "🧹clear"),
    "change-zone-occupancy-profile-noop": ("change-zone-occupancy-profile", "🕰change-zone-occupancy-profile", "🟰noop"),
    "change-zone-occupancy-profile-gone": ("change-zone-occupancy-profile", "🕰change-zone-occupancy-profile", "❓gone"),
    "change-zone-fan-schedule-clear": ("change-zone-fan-schedule", "🌀change-zone-fan-schedule", "🧹clear"),
    "change-zone-fan-schedule-noop": ("change-zone-fan-schedule", "🌀change-zone-fan-schedule", "🟰noop"),
    "change-zone-fan-schedule-gone": ("change-zone-fan-schedule", "🌀change-zone-fan-schedule", "❓gone"),
    "change-air-treatment-evidence": ("🌬change-air-treatment-evidence", "✅apply"),
    "change-zone-facade-daylight": ("☀️change-zone-facade-daylight", "✅apply"),
    "change-zone-lighting-room-index": ("💡️change-zone-lighting-room-index", "✅apply"),
    "change-zone-lighting-room-index-clear": ("change-zone-lighting-room-index", "💡️change-zone-lighting-room-index", "🧹clear"),
    "change-zone-lighting-room-index-noop": ("change-zone-lighting-room-index", "💡️change-zone-lighting-room-index", "🟰noop"),
    "change-zone-lighting-room-index-gone": ("change-zone-lighting-room-index", "💡️change-zone-lighting-room-index", "❓gone"),
    "change-zone-facade-daylight-clear": ("change-zone-facade-daylight", "☀️change-zone-facade-daylight", "🧹clear"),
    "change-zone-facade-daylight-noop": ("change-zone-facade-daylight", "☀️change-zone-facade-daylight", "🟰noop"),
    "change-zone-facade-daylight-gone": ("change-zone-facade-daylight", "☀️change-zone-facade-daylight", "❓gone"),
    "change-thermal-bridge-correction": ("🌉change-thermal-bridge-correction", "✅apply"),
    "change-building-category": ("🏠️change-building-category", "✅apply"),
    "change-attachment": ("🧱change-attachment", "✅apply"),
    "change-use-class": ("🏷️change-use-class", "✅apply"),
    "change-method": ("🧮change-method", "✅apply"),
    "change-net-floor-area-m2": ("📐️change-net-floor-area-m2", "✅apply"),
    "change-heated-volume-m3": ("📦change-heated-volume-m3", "✅apply"),
    "change-geg-qp-factor": ("⚖️change-geg-qp-factor", "✅apply"),
    "change-delta-u-wb": ("🌉change-delta-u-wb", "✅apply"),
    "change-automation-class": ("🎛️change-automation-class", "✅apply"),
    "change-construction-state": ("🏗️change-construction-state", "✅apply"),
    "change-stated-zero": ("0️⃣️change-stated-zero", "✅apply"),
    "remove-stated-zero": ("🕳️remove-stated-zero", "✅apply"),
    "specify-dhw-system-stated-zero": ("specify-dhw-system", "🚿specify-dhw-system", "0️⃣️stated-zero"),
    "insert-zone-stated-zero": ("insert-zone", "➕insert-zone", "0️⃣️stated-zero"),
    "remove-zone-stated-zero": ("remove-zone", "➖remove-zone", "0️⃣️stated-zero"),
    "change-zone-occupants-stated-zero": ("change-zone-occupants", "🔵change-zone-occupants", "0️⃣️stated-zero"),
    "change-zone-lighting-power-wm2-stated-zero": ("change-zone-lighting-power-wm2", "🟨change-zone-lighting-power-wm2", "0️⃣️stated-zero"),
    "specify-heating-system": ("🔥specify-heating-system", "✅apply"),
    "specify-dhw-system": ("🚿specify-dhw-system", "✅apply"),
    "update-ventilation": ("🌬️update-ventilation", "✅apply"),
    "update-cooling": ("❄️update-cooling", "✅apply"),
    "update-lighting": ("💡update-lighting", "✅apply"),
    "update-renewables": ("☀️update-renewables", "✅apply"),
    "insert-zone": ("➕insert-zone", "✅apply"),
    "remove-zone": ("➖remove-zone", "✅apply"),
    "change-zone-label-en": ("🟠change-zone-label-en", "✅apply"),
    "change-zone-label-de": ("🟡change-zone-label-de", "✅apply"),
    "change-zone-usage-profile": ("🟢change-zone-usage-profile", "✅apply"),
    "change-zone-occupants": ("🔵change-zone-occupants", "✅apply"),
    "change-zone-area-m2": ("🟣change-zone-area-m2", "✅apply"),
    "change-zone-volume-m3": ("🟤change-zone-volume-m3", "✅apply"),
    "change-zone-theta-i-heat-c": ("🔴change-zone-theta-i-heat-c", "✅apply"),
    "change-zone-theta-i-cool-c": ("🟥change-zone-theta-i-cool-c", "✅apply"),
    "change-zone-internal-gains-wm2": ("🟧change-zone-internal-gains-wm2", "✅apply"),
    "change-zone-lighting-power-wm2": ("🟨change-zone-lighting-power-wm2", "✅apply"),
    "change-zone-thermal-mass": ("🧊change-zone-thermal-mass", "✅apply"),
    "insert-element": ("🆕insert-element", "✅apply"),
    "remove-element": ("🚮remove-element", "✅apply"),
    "change-element-label-en": ("🟩change-element-label-en", "✅apply"),
    "change-element-label-de": ("🟦change-element-label-de", "✅apply"),
    "change-element-kind": ("🟪change-element-kind", "✅apply"),
    "change-element-zone-id": ("🟫change-element-zone-id", "✅apply"),
    "change-element-area-m2": ("⬜change-element-area-m2", "✅apply"),
    "change-element-orientation-deg": ("🔶change-element-orientation-deg", "✅apply"),
    "change-element-tilt-deg": ("🔷change-element-tilt-deg", "✅apply"),
    "change-element-g-value": ("🔸change-element-g-value", "✅apply"),
    "change-element-fc": ("🔹change-element-fc", "✅apply"),
    "change-element-transparent-area-ratio": ("🔅change-element-transparent-area-ratio", "✅apply"),
    "change-element-adjacency": ("🔻change-element-adjacency", "✅apply"),
    "change-element-u": ("🌡️change-element-u", "✅apply"),
    "update-climate": ("🌦️update-climate", "🟰noop"),
    "change-net-floor-area-m2-rule": ("change-net-floor-area-m2", "📐️change-net-floor-area-m2", "🚫rule"),
    "change-heated-volume-m3-rule": ("change-heated-volume-m3", "📦change-heated-volume-m3", "🚫rule"),
    "change-geg-qp-factor-rule": ("change-geg-qp-factor", "⚖️change-geg-qp-factor", "🚫rule"),
    "change-delta-u-wb-rule": ("change-delta-u-wb", "🌉change-delta-u-wb", "🚫rule"),
    "insert-zone-dupe": ("insert-zone", "➕insert-zone", "⛔dupe"),
    "remove-zone-gone": ("remove-zone", "➖remove-zone", "❓gone"),
    "change-zone-label-en-noop": ("change-zone-label-en", "🟠change-zone-label-en", "🟰noop"),
    "change-zone-label-en-gone": ("change-zone-label-en", "🟠change-zone-label-en", "❓gone"),
    "change-zone-label-de-noop": ("change-zone-label-de", "🟡change-zone-label-de", "🟰noop"),
    "change-zone-label-de-gone": ("change-zone-label-de", "🟡change-zone-label-de", "❓gone"),
    "change-zone-usage-profile-noop": ("change-zone-usage-profile", "🟢change-zone-usage-profile", "🟰noop"),
    "change-zone-usage-profile-gone": ("change-zone-usage-profile", "🟢change-zone-usage-profile", "❓gone"),
    "change-zone-occupants-noop": ("change-zone-occupants", "🔵change-zone-occupants", "🟰noop"),
    "change-zone-occupants-gone": ("change-zone-occupants", "🔵change-zone-occupants", "❓gone"),
    "change-zone-occupants-rule": ("change-zone-occupants", "🔵change-zone-occupants", "🚫rule"),
    "change-zone-area-m2-noop": ("change-zone-area-m2", "🟣change-zone-area-m2", "🟰noop"),
    "change-zone-area-m2-gone": ("change-zone-area-m2", "🟣change-zone-area-m2", "❓gone"),
    "change-zone-area-m2-rule": ("change-zone-area-m2", "🟣change-zone-area-m2", "🚫rule"),
    "change-zone-volume-m3-noop": ("change-zone-volume-m3", "🟤change-zone-volume-m3", "🟰noop"),
    "change-zone-volume-m3-gone": ("change-zone-volume-m3", "🟤change-zone-volume-m3", "❓gone"),
    "change-zone-volume-m3-rule": ("change-zone-volume-m3", "🟤change-zone-volume-m3", "🚫rule"),
    "change-zone-theta-i-heat-c-noop": ("change-zone-theta-i-heat-c", "🔴change-zone-theta-i-heat-c", "🟰noop"),
    "change-zone-theta-i-heat-c-gone": ("change-zone-theta-i-heat-c", "🔴change-zone-theta-i-heat-c", "❓gone"),
    "change-zone-theta-i-heat-c-rule": ("change-zone-theta-i-heat-c", "🔴change-zone-theta-i-heat-c", "🚫rule"),
    "change-zone-theta-i-cool-c-noop": ("change-zone-theta-i-cool-c", "🟥change-zone-theta-i-cool-c", "🟰noop"),
    "change-zone-theta-i-cool-c-gone": ("change-zone-theta-i-cool-c", "🟥change-zone-theta-i-cool-c", "❓gone"),
    "change-zone-theta-i-cool-c-rule": ("change-zone-theta-i-cool-c", "🟥change-zone-theta-i-cool-c", "🚫rule"),
    "change-zone-internal-gains-wm2-noop": ("change-zone-internal-gains-wm2", "🟧change-zone-internal-gains-wm2", "🟰noop"),
    "change-zone-internal-gains-wm2-gone": ("change-zone-internal-gains-wm2", "🟧change-zone-internal-gains-wm2", "❓gone"),
    "change-zone-internal-gains-wm2-rule": ("change-zone-internal-gains-wm2", "🟧change-zone-internal-gains-wm2", "🚫rule"),
    "change-zone-lighting-power-wm2-noop": ("change-zone-lighting-power-wm2", "🟨change-zone-lighting-power-wm2", "🟰noop"),
    "change-zone-lighting-power-wm2-gone": ("change-zone-lighting-power-wm2", "🟨change-zone-lighting-power-wm2", "❓gone"),
    "change-zone-lighting-power-wm2-rule": ("change-zone-lighting-power-wm2", "🟨change-zone-lighting-power-wm2", "🚫rule"),
    "change-zone-thermal-mass-noop": ("change-zone-thermal-mass", "🧊change-zone-thermal-mass", "🟰noop"),
    "change-zone-thermal-mass-gone": ("change-zone-thermal-mass", "🧊change-zone-thermal-mass", "❓gone"),
    "change-zone-thermal-mass-rule": ("change-zone-thermal-mass", "🧊change-zone-thermal-mass", "🚫rule"),
    "insert-element-dupe": ("insert-element", "🆕insert-element", "⛔dupe"),
    "remove-element-gone": ("remove-element", "🚮remove-element", "❓gone"),
    "change-element-label-en-noop": ("change-element-label-en", "🟩change-element-label-en", "🟰noop"),
    "change-element-label-en-gone": ("change-element-label-en", "🟩change-element-label-en", "❓gone"),
    "change-element-label-de-noop": ("change-element-label-de", "🟦change-element-label-de", "🟰noop"),
    "change-element-label-de-gone": ("change-element-label-de", "🟦change-element-label-de", "❓gone"),
    "change-element-kind-noop": ("change-element-kind", "🟪change-element-kind", "🟰noop"),
    "change-element-kind-gone": ("change-element-kind", "🟪change-element-kind", "❓gone"),
    "change-element-zone-id-noop": ("change-element-zone-id", "🟫change-element-zone-id", "🟰noop"),
    "change-element-zone-id-gone": ("change-element-zone-id", "🟫change-element-zone-id", "❓gone"),
    "change-element-area-m2-noop": ("change-element-area-m2", "⬜change-element-area-m2", "🟰noop"),
    "change-element-area-m2-gone": ("change-element-area-m2", "⬜change-element-area-m2", "❓gone"),
    "change-element-area-m2-rule": ("change-element-area-m2", "⬜change-element-area-m2", "🚫rule"),
    "change-element-orientation-deg-noop": ("change-element-orientation-deg", "🔶change-element-orientation-deg", "🟰noop"),
    "change-element-orientation-deg-gone": ("change-element-orientation-deg", "🔶change-element-orientation-deg", "❓gone"),
    "change-element-orientation-deg-rule": ("change-element-orientation-deg", "🔶change-element-orientation-deg", "🚫rule"),
    "change-element-tilt-deg-noop": ("change-element-tilt-deg", "🔷change-element-tilt-deg", "🟰noop"),
    "change-element-tilt-deg-gone": ("change-element-tilt-deg", "🔷change-element-tilt-deg", "❓gone"),
    "change-element-tilt-deg-rule": ("change-element-tilt-deg", "🔷change-element-tilt-deg", "🚫rule"),
    "change-element-g-value-noop": ("change-element-g-value", "🔸change-element-g-value", "🟰noop"),
    "change-element-g-value-gone": ("change-element-g-value", "🔸change-element-g-value", "❓gone"),
    "change-element-g-value-rule": ("change-element-g-value", "🔸change-element-g-value", "🚫rule"),
    "change-element-fc-noop": ("change-element-fc", "🔹change-element-fc", "🟰noop"),
    "change-element-fc-gone": ("change-element-fc", "🔹change-element-fc", "❓gone"),
    "change-element-fc-rule": ("change-element-fc", "🔹change-element-fc", "🚫rule"),
    "change-element-transparent-area-ratio-clear": ("change-element-transparent-area-ratio", "🔅change-element-transparent-area-ratio", "🧹clear"),
    "change-element-transparent-area-ratio-noop": ("change-element-transparent-area-ratio", "🔅change-element-transparent-area-ratio", "🟰noop"),
    "change-element-transparent-area-ratio-gone": ("change-element-transparent-area-ratio", "🔅change-element-transparent-area-ratio", "❓gone"),
    "change-element-transparent-area-ratio-rule": ("change-element-transparent-area-ratio", "🔅change-element-transparent-area-ratio", "🚫rule"),
    "change-element-adjacency-noop": ("change-element-adjacency", "🔻change-element-adjacency", "🟰noop"),
    "change-element-adjacency-gone": ("change-element-adjacency", "🔻change-element-adjacency", "❓gone"),
}

#: 📐️ Each kind's committed leaf payload schema, read where the subset keeps it; its stated bounds are the payload's.
SCHEMAS = {kind: json.loads((Path(__file__).resolve().parents[2] / "🧬️schema" / "🧬️mutations" / VECTORS[kind][0] / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8")) for kind in KINDS}

#: 🧬️ The committed snapshot schema the leaf payload schemas reference (`MonthlyClimate` bounds of `update-climate`).
DOCUMENTS = [json.loads((Path(__file__).resolve().parents[2] / "🧬️schema" / "📸️snapshot" / "🔣️.json").read_text(encoding="utf-8"))]

#: 🗣️ The real committed DIN V 18599 document, read where the domain already keeps it.
DSL_ASSET = "asset://🎬️demo/🗣️.dsl.semio"

#: ✉️ The envelope token that artifact's text preamble must carry.
ENVELOPE = "norm.din18599.dsl"
# endregion 🔖️Vocabulary


# region 🔖️Registration
def nullable_fields(record):
    """🫙 The fields of one snapshot record whose committed schema admits `null`."""
    return [name for name, node in record["properties"].items() if {"type": "null"} in node.get("anyOf", node.get("oneOf", [])) or "null" in node.get("type", ()) or None in node.get("enum", ())]


def retain_nullable_fields(_base, after):
    """🫙 The document writes a cleared slot as an explicit `null`, never as an absent key."""
    definitions = DOCUMENTS[0]["$defs"]
    for record, rows in ((DOCUMENTS[0], [after]), (definitions["ThermalZone"], after["zones"]), (definitions["EnvelopeElement"], after["elements"])):
        for row in rows:
            for name in nullable_fields(record):
                row.setdefault(name, None)
    return after


def adapter():
    """🧭️ Registration is by FULL expanded scenario id, so this mirrors the feature's `Examples` tables
    exactly. Oracle role only: registering these handlers as subjects as well would make the reference
    its own subject and manufacture a guaranteed-green self-comparison."""
    return build_adapter(Subset("DIN 18599", KINDS, VECTORS, DSL_ASSET, ENVELOPE, schemas=SCHEMAS, documents=DOCUMENTS, settle=(retain_nullable_fields,)))
# endregion 🔖️Registration
