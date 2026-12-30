"""🐍️ DIN EN 16798's contribution to the norm reference implementation — the four things that are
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
#: 🏷️ Every kind of `Din16798Mutation`, in the committed catalog's (declaration) order.
KINDS = [
    "change-annex",
    "change-theta-rm",
    "change-outdoor-co2",
    "change-envelope-n50",
    "change-envelope-volume",
    "change-cellar-area",
    "change-cellar-ventilation",
    "change-night-setback",
    "insert-zone",
    "remove-zone",
    "change-zone-usage-type",
    "change-zone-floor-area",
    "change-zone-occupants",
    "change-zone-comfort-category",
    "change-zone-pollution-class",
    "change-zone-comfort-model",
    "change-zone-t-op-winter",
    "change-zone-t-op-summer",
    "change-zone-air-speed",
    "change-zone-clothing",
    "change-zone-metabolic-rate",
    "change-zone-rh",
    "change-zone-outdoor-air",
    "change-zone-co2",
    "change-zone-illuminance",
    "change-zone-noise",
    "change-zone-vent-system-id",
    "change-zone-turbulence",
    "change-zone-vent-method",
    "insert-vent-system",
    "remove-vent-system",
    "change-vent-system-type",
    "change-vent-sfp",
    "change-vent-sfp-class",
    "change-vent-heat-recovery",
    "change-vent-oda-class",
    "change-vent-filter-sup",
    "change-vent-inspection",
    "change-vent-duct-class",
    "change-vent-duct-leakage",
    "change-vent-design-airflow",
    "change-zone-name",
    "change-zone-id",
    "change-vent-name",
    "change-vent-id",
    "change-vent-fan-flow",
    "change-vent-fan-run-hours",
    "change-vent-duct-test-pressure",
    "change-vent-humidification-required",
    "change-vent-humidification-provided",
    "change-zone-local-thermal-comfort",
    "clear-zone-local-thermal-comfort",
    "change-zone-hourly-comfort",
    "clear-zone-hourly-comfort",
    "change-vent-monthly-fan-evidence",
    "clear-vent-monthly-fan-evidence",
    "change-vent-inspection-evidence",
    "clear-vent-inspection-evidence",
    "change-zone-unoccupied-ventilation",
    "clear-zone-unoccupied-ventilation",
    "change-zone-ventilation-effectiveness",
    "clear-zone-ventilation-effectiveness",
    "change-zone-ventilation-effectiveness-reference",
    "clear-zone-ventilation-effectiveness-reference",
    "change-zone-local-air-temperature-c",
    "clear-zone-local-air-temperature-c",
    "change-zone-mechanical-cooling",
    "change-envelope-pressure-test",
    "change-site-wind",
    "change-steady-pressure",
]

#: 🧫️ The committed specification vector each kind is measured on, as (leaf directory, scenario directory), and each
#: further refusal, no-op or clamp vector, keyed by its `<kind>-<slug>` row as (kind, leaf directory, scenario directory).
VECTORS = {
    "change-zone-local-thermal-comfort": ("🌡️change-zone-local-thermal-comfort", "✅apply"),
    "clear-zone-local-thermal-comfort": ("🧊️clear-zone-local-thermal-comfort", "✅apply"),
    "change-zone-hourly-comfort": ("🗓️change-zone-hourly-comfort", "✅apply"),
    "clear-zone-hourly-comfort": ("🧹️clear-zone-hourly-comfort", "✅apply"),
    "change-annex": ("🌍️change-annex", "✅apply"),
    "change-theta-rm": ("🔄️change-theta-rm", "✅apply"),
    "change-outdoor-co2": ("🌫️change-outdoor-co2", "✅apply"),
    "change-envelope-n50": ("🏠️change-envelope-n50", "✅apply"),
    "change-envelope-volume": ("📦️change-envelope-volume", "✅apply"),
    "change-cellar-area": ("🏚️change-cellar-area", "✅apply"),
    "change-cellar-ventilation": ("🌀change-cellar-ventilation", "✅apply"),
    "change-night-setback": ("🌙️change-night-setback", "✅apply"),
    "insert-zone": ("➕️insert-zone", "✅apply"),
    "remove-zone": ("➖️remove-zone", "✅apply"),
    "remove-zone-middle-row": ("remove-zone", "➖️remove-zone", "🔬️middle-row"),
    "change-zone-usage-type": ("🏢️change-zone-usage-type", "✅apply"),
    "change-zone-floor-area": ("📐️change-zone-floor-area", "✅apply"),
    "change-zone-occupants": ("👥️change-zone-occupants", "✅apply"),
    "change-zone-comfort-category": ("🛋️change-zone-comfort-category", "✅apply"),
    "change-zone-pollution-class": ("🏭️change-zone-pollution-class", "✅apply"),
    "change-zone-comfort-model": ("🧭️change-zone-comfort-model", "✅apply"),
    "change-zone-t-op-winter": ("❄️change-zone-t-op-winter", "✅apply"),
    "change-zone-t-op-summer": ("☀️change-zone-t-op-summer", "✅apply"),
    "change-zone-air-speed": ("💨change-zone-air-speed", "✅apply"),
    "change-zone-clothing": ("👔change-zone-clothing", "✅apply"),
    "change-zone-metabolic-rate": ("🏃️change-zone-metabolic-rate", "✅apply"),
    "change-zone-rh": ("💧️change-zone-rh", "✅apply"),
    "change-zone-outdoor-air": ("💨️change-zone-outdoor-air", "✅apply"),
    "change-zone-co2": ("🫧change-zone-co2", "✅apply"),
    "change-zone-illuminance": ("💡change-zone-illuminance", "✅apply"),
    "change-zone-noise": ("🔊️change-zone-noise", "✅apply"),
    "change-zone-vent-system-id": ("🔗change-zone-vent-system-id", "✅apply"),
    "change-zone-turbulence": ("💨change-zone-turbulence", "✅apply"),
    "change-zone-vent-method": ("📐️change-zone-vent-method", "✅apply"),
    "insert-vent-system": ("🆕️insert-vent-system", "✅apply"),
    "remove-vent-system": ("🗑️remove-vent-system", "✅apply"),
    "remove-vent-system-middle-row": ("remove-vent-system", "🗑️remove-vent-system", "🔬️middle-row"),
    "change-vent-system-type": ("⚙️change-vent-system-type", "✅apply"),
    "change-vent-sfp": ("🌀️change-vent-sfp", "✅apply"),
    "change-vent-sfp-class": ("🎓️change-vent-sfp-class", "✅apply"),
    "change-vent-heat-recovery": ("♻️change-vent-heat-recovery", "✅apply"),
    "change-vent-oda-class": ("🏞️change-vent-oda-class", "✅apply"),
    "change-vent-filter-sup": ("🧽change-vent-filter-sup", "✅apply"),
    "change-vent-inspection": ("📅️change-vent-inspection", "✅apply"),
    "change-vent-duct-class": ("🧱change-vent-duct-class", "✅apply"),
    "change-vent-duct-leakage": ("🕳️change-vent-duct-leakage", "✅apply"),
    "change-vent-design-airflow": ("🌬️change-vent-design-airflow", "✅apply"),
    "change-zone-name": ("🏷️change-zone-name", "✅apply"),
    "change-zone-id": ("🆔️change-zone-id", "✅apply"),
    "change-vent-name": ("📛change-vent-name", "✅apply"),
    "change-vent-id": ("🪪change-vent-id", "✅apply"),
    "change-vent-fan-flow": ("🌪️change-vent-fan-flow", "✅apply"),
    "change-vent-fan-run-hours": ("⏱️change-vent-fan-run-hours", "✅apply"),
    "change-vent-duct-test-pressure": ("🧪change-vent-duct-test-pressure", "✅apply"),
    "change-vent-humidification-required": ("💦change-vent-humidification-required", "✅apply"),
    "change-vent-humidification-provided": ("🚿change-vent-humidification-provided", "✅apply"),
    "change-zone-unoccupied-ventilation": ("🌛️change-zone-unoccupied-ventilation", "✅apply"),
    "clear-zone-unoccupied-ventilation": ("🌜️clear-zone-unoccupied-ventilation", "✅apply"),
    "change-zone-ventilation-effectiveness": ("🌡️change-zone-ventilation-effectiveness", "✅apply"),
    "clear-zone-ventilation-effectiveness": ("🌡️clear-zone-ventilation-effectiveness", "✅apply"),
    "change-zone-ventilation-effectiveness-reference": ("📎️change-zone-ventilation-effectiveness-reference", "✅apply"),
    "clear-zone-ventilation-effectiveness-reference": ("📎️clear-zone-ventilation-effectiveness-reference", "✅apply"),
    "change-zone-local-air-temperature-c": ("🌡️change-zone-local-air-temperature-c", "✅apply"),
    "clear-zone-local-air-temperature-c": ("🌡️clear-zone-local-air-temperature-c", "✅apply"),
    "change-zone-mechanical-cooling": ("🆒️change-zone-mechanical-cooling", "✅apply"),
    "change-envelope-pressure-test": ("📐️change-envelope-pressure-test", "✅apply"),
    "change-site-wind": ("💨️change-site-wind", "✅apply"),
    "change-steady-pressure": ("🌀️change-steady-pressure", "✅apply"),
    "change-steady-pressure-clear": ("change-steady-pressure", "🌀️change-steady-pressure", "🧹clear"),
    "change-steady-pressure-noop": ("change-steady-pressure", "🌀️change-steady-pressure", "🟰noop"),
    "change-site-wind-clear": ("change-site-wind", "💨️change-site-wind", "🧹clear"),
    "change-site-wind-noop": ("change-site-wind", "💨️change-site-wind", "🟰noop"),
    "change-envelope-pressure-test-clear": ("change-envelope-pressure-test", "📐️change-envelope-pressure-test", "🧹clear"),
    "change-envelope-pressure-test-noop": ("change-envelope-pressure-test", "📐️change-envelope-pressure-test", "🟰noop"),
    "change-vent-inspection-evidence": ("🗂️change-vent-inspection-evidence", "✅apply"),
    "change-vent-inspection-evidence-replace": ("change-vent-inspection-evidence", "🗂️change-vent-inspection-evidence", "🔄️replace"),
    "change-vent-inspection-evidence-noop": ("change-vent-inspection-evidence", "🗂️change-vent-inspection-evidence", "🟰noop"),
    "clear-vent-inspection-evidence": ("🧽️clear-vent-inspection-evidence", "✅apply"),
    "clear-vent-inspection-evidence-absent": ("clear-vent-inspection-evidence", "🧽️clear-vent-inspection-evidence", "⏸️absent"),
    "change-vent-monthly-fan-evidence": ("📅️change-vent-monthly-fan-evidence", "✅apply"),
    "change-vent-monthly-fan-evidence-replace": ("change-vent-monthly-fan-evidence", "📅️change-vent-monthly-fan-evidence", "🔄️replace"),
    "change-vent-monthly-fan-evidence-noop": ("change-vent-monthly-fan-evidence", "📅️change-vent-monthly-fan-evidence", "🟰noop"),
    "clear-vent-monthly-fan-evidence": ("🧹️clear-vent-monthly-fan-evidence", "✅apply"),
    "clear-vent-monthly-fan-evidence-absent": ("clear-vent-monthly-fan-evidence", "🧹️clear-vent-monthly-fan-evidence", "⏸️absent"),
    "change-zone-ventilation-effectiveness-noop": ("change-zone-ventilation-effectiveness", "🌡️change-zone-ventilation-effectiveness", "🟰noop"),
    "clear-zone-ventilation-effectiveness-absent": ("clear-zone-ventilation-effectiveness", "🌡️clear-zone-ventilation-effectiveness", "⏸️absent"),
    "change-zone-ventilation-effectiveness-reference-noop": ("change-zone-ventilation-effectiveness-reference", "📎️change-zone-ventilation-effectiveness-reference", "🟰noop"),
    "clear-zone-ventilation-effectiveness-reference-absent": ("clear-zone-ventilation-effectiveness-reference", "📎️clear-zone-ventilation-effectiveness-reference", "⏸️absent"),
    "change-zone-local-air-temperature-c-noop": ("change-zone-local-air-temperature-c", "🌡️change-zone-local-air-temperature-c", "🟰noop"),
    "clear-zone-local-air-temperature-c-absent": ("clear-zone-local-air-temperature-c", "🌡️clear-zone-local-air-temperature-c", "⏸️absent"),
    "insert-zone-dupe": ("insert-zone", "➕️insert-zone", "⛔dupe"),
    "insert-zone-clamp": ("insert-zone", "➕️insert-zone", "📏clamp"),
    "remove-zone-gone": ("remove-zone", "➖️remove-zone", "❓gone"),
    "insert-vent-system-dupe": ("insert-vent-system", "🆕️insert-vent-system", "⛔dupe"),
    "insert-vent-system-clamp": ("insert-vent-system", "🆕️insert-vent-system", "📏clamp"),
    "remove-vent-system-gone": ("remove-vent-system", "🗑️remove-vent-system", "❓gone"),
}

#: 📐️ Each kind's committed leaf payload schema, read where the subset keeps it; its stated bounds are the payload's.
SCHEMAS = {kind: json.loads((Path(__file__).resolve().parents[2] / "🧬️schema" / "🧬️mutations" / VECTORS[kind][0] / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8")) for kind in KINDS}

#: 📸️ The committed snapshot schema, whose declared defaults spell a cleared evidence slot as an explicit null.
SNAPSHOT_SCHEMA = json.loads((Path(__file__).resolve().parents[2] / "🧬️schema" / "📸️snapshot" / "🔣️.json").read_text(encoding="utf-8"))

#: 🗣️ The real committed DIN EN 16798 document, read where the domain already keeps it.
DSL_ASSET = "asset://🏢️compliant-office/🗣️.dsl.semio"

#: ✉️ The envelope token that artifact's text preamble must carry.
ENVELOPE = "norm.din16798.dsl"
# endregion 🔖️Vocabulary


# region 🔖️Registration
def adapter():
    """🧭️ Registration is by FULL expanded scenario id, so this mirrors the feature's `Examples` tables
    exactly. Oracle role only: registering these handlers as subjects as well would make the reference
    its own subject and manufacture a guaranteed-green self-comparison."""
    return build_adapter(Subset("DIN 16798", KINDS, VECTORS, DSL_ASSET, ENVELOPE, schemas=SCHEMAS, snapshot_schema=SNAPSHOT_SCHEMA))
# endregion 🔖️Registration
