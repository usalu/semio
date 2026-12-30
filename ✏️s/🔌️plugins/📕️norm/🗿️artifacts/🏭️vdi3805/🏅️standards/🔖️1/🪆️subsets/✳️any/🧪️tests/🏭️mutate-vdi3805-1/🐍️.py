"""🐍️ VDI 3805's contribution to the norm reference implementation — the four things that are
genuinely per-standard, and nothing else.

The second producer this case's differential comparison needs is
`semio_norm_vocabulary`, the ONE independent Python implementation of the norm mutation vocabulary,
imported here rather than copied. Its module docstring carries the survey that established no
third-party library reads or writes `s.norm.*`, the two committed documents it was written from, and
the honest boundary on the `.dsl.semio` carrier. This file adds no verb, no addressing rule and no
carrier rule: everything below is DATA read off this subset's own committed catalog, its own
committed specification vectors and its own committed example document.

Stating it this way is the point. The fifteen norm adapters used to hold fifteen byte-identical
copies of that engine, which made the reference surface read as fifteen independent implementations
when it was one. One import says what fifteen copies concealed — a shared bug here agrees with itself
in all fifteen cases, and that is now visible instead of pretended.
"""

from __future__ import annotations

# region 🔖️Imports
from decimal import Decimal
from importlib import import_module

_vocabulary = import_module("🐍️")
Subset = _vocabulary.Subset
build_adapter = _vocabulary.build_adapter
Refused = _vocabulary.Refused

# endregion 🔖️Imports


# region 🔖️Vocabulary
#: 🏷️ Every kind this subset's committed catalog declares, in catalog order.
KINDS = [
    "change-manufacturer-file",
    "change-limits",
    "change-correction-as-of",
    "change-strict-mode",
    "change-edition-profile",
    "remove-edition-profile",
    "add-product",
    "remove-product",
    "rename-product",
    "change-product-configuration",
    "change-product-records",
    "add-geometry",
    "remove-geometry",
    "resize-geometry",
    "add-geometry-connection",
    "remove-geometry-connection",
    "change-geometry-parameters",
    "add-curve",
    "remove-curve",
    "change-curve-points",
    "change-catalog-extensions",
    "change-record-extensions",
    "change-stated-zero",
    "remove-stated-zero",
]

#: 🧫️ The committed specification vectors: each kind's `✅apply` vector as (triad directory, fixture), and each refusal row
#: `<kind>-<slug>` as (kind, triad directory, fixture).
VECTORS = {
    "change-manufacturer-file": ("🏭️change-manufacturer-file", "✅apply"),
    "change-limits": ("🚧️change-limits", "✅apply"),
    "change-correction-as-of": ("📅️change-correction-as-of", "✅apply"),
    "change-strict-mode": ("🔒️change-strict-mode", "✅apply"),
    "change-edition-profile": ("🔖️change-edition-profile", "✅apply"),
    "remove-edition-profile": ("🧹️remove-edition-profile", "✅apply"),
    "add-product": ("📦️add-product", "✅apply"),
    "remove-product": ("🗑️remove-product", "✅apply"),
    "rename-product": ("🏷️rename-product", "✅apply"),
    "change-product-configuration": ("🎛️change-product-configuration", "✅apply"),
    "change-product-records": ("🧾️change-product-records", "✅apply"),
    "add-geometry": ("🧊️add-geometry", "✅apply"),
    "remove-geometry": ("🚮️remove-geometry", "✅apply"),
    "resize-geometry": ("📐️resize-geometry", "✅apply"),
    "add-geometry-connection": ("🔌️add-geometry-connection", "✅apply"),
    "remove-geometry-connection": ("✂️remove-geometry-connection", "✅apply"),
    "change-geometry-parameters": ("🧮️change-geometry-parameters", "✅apply"),
    "add-curve": ("📈️add-curve", "✅apply"),
    "remove-curve": ("📉️remove-curve", "✅apply"),
    "change-curve-points": ("📍️change-curve-points", "✅apply"),
    "change-catalog-extensions": ("🧩️change-catalog-extensions", "✅apply"),
    "change-record-extensions": ("🪪️change-record-extensions", "✅apply"),
    "change-stated-zero": ("0️⃣️change-stated-zero", "✅apply"),
    "remove-stated-zero": ("🕳️remove-stated-zero", "✅apply"),
    "remove-geometry-connection-middle": ("remove-geometry-connection", "✂️remove-geometry-connection", "🧭️middle"),
    "remove-product-middle": ("remove-product", "🗑️remove-product", "🧭️middle"),
    "change-product-configuration-synced": ("change-product-configuration", "🎛️change-product-configuration", "🔗️synced"),
    "change-product-configuration-without-record": ("change-product-configuration", "🎛️change-product-configuration", "📭️without-record"),
    "change-product-configuration-stated-zero": ("change-product-configuration", "🎛️change-product-configuration", "0️⃣️stated-zero"),
    "remove-product-stated-zero": ("remove-product", "🗑️remove-product", "0️⃣️stated-zero"),
    "remove-curve-stated-zero": ("remove-curve", "📉️remove-curve", "0️⃣️stated-zero"),
    "change-curve-points-stated-zero": ("change-curve-points", "📍️change-curve-points", "0️⃣️stated-zero"),
    "change-product-configuration-respelled": ("change-product-configuration", "🎛️change-product-configuration", "🪞️respelled"),
}

#: 🗣️ The real committed VDI 3805 document, read where the domain already keeps it.
DSL_ASSET = "asset://🎬️demo/🗣️.dsl.semio"

#: ✉️ The envelope token that artifact's text preamble must carry.
ENVELOPE = "norm.vdi3805.dsl"
# endregion 🔖️Vocabulary


# region 🔖️Settling
def written(value):
    """🔢 A value the way a native record spells it: text as is, whole numbers without a fraction, the shortest decimal spelling otherwise."""
    return value if isinstance(value, str) else str(int(value)) if float(value).is_integer() else format(Decimal(repr(value)), "f")


#: 📐 The 210 record of a heating valve (VDI 3805 sheet 2): the typed attributes in record order, `kvs` in m3/h.
VALVE_RECORD = (("dn", lambda a: a["dn"]), ("kvs", lambda a: a["kvsM3S"] * 3600.0), ("pressure_class", lambda a: a["pressureClass"]), ("connection_type", lambda a: a["connectionType"]), ("authority_min", lambda a: a["authorityMin"]), ("authority_max", lambda a: a["authorityMax"]))


def record_of(attributes):
    """📐 The fields of the 210 record that mirrors `attributes`, or `None` for a sheet kind this reading does not state."""
    if attributes.get("kind") != "valveHeating":
        return None
    return ["210"] + [value for name, read in VALVE_RECORD for value in (name, written(read(attributes)))]


def mirrors(fields, attributes):
    """🪞 Whether a 210 record states `attributes`: as written, or with the same values in another spelling (`0.70` for `0.7`)."""
    if fields == record_of(attributes):
        return True
    if attributes.get("kind") != "valveHeating" or fields[1::2] != [name for name, _ in VALVE_RECORD]:
        return False
    held = [read(attributes) for _, read in VALVE_RECORD]
    return all(text == value if isinstance(value, str) else float(text) == float(value) for text, value in zip(fields[2::2], held))


def settle(base, after):
    """🔄 A configuration that moves a product's typed attributes carries its 210 record along when that record mirrors the attributes it had (the Part 1 sync check); a record that already diverged stays authoritative."""
    held = {product["identity"]["articleNumber"]: product for product in base["catalog"]["products"]}
    for product in after["catalog"]["products"]:
        before = held.get(product["identity"]["articleNumber"])
        if before is None or before["configuration"]["attributes"] == product["configuration"]["attributes"]:
            continue
        record = next((row for row in product["records"] if row["family"] == "210"), None)
        if record is None or not mirrors(record["fields"], before["configuration"]["attributes"]):
            continue
        mirrored = record_of(product["configuration"]["attributes"])
        if mirrored is None:
            raise Refused("the 210 record of a %r product is not stated by this reading" % product["configuration"]["attributes"].get("kind"))
        record["fields"] = mirrored
    return after
# endregion 🔖️Settling


# region 🔖️Registration
def adapter():
    """🧭️ Registration is by FULL expanded scenario id, so this mirrors the feature's `Examples` tables
    exactly. Oracle role only: registering these handlers as subjects as well would make the reference
    its own subject and manufacture a guaranteed-green self-comparison."""
    return build_adapter(Subset("VDI 3805", KINDS, VECTORS, DSL_ASSET, ENVELOPE, settle=(settle,)))
# endregion 🔖️Registration
