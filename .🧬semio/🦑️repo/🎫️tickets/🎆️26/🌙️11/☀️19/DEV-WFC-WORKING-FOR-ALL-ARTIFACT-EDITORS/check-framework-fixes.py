"""🛡️ Reports framework fixes of this ticket that a later save on another machine has replaced. Exit status 1 when one is gone."""
import glob, sys

OS = "🧰️framework/🛍️products/💻️os/🔨️modules/"
FIXES = [
    (OS + "🧠️neural/⚙️engine/⏱️evaluation/🦀️.rs", "#[value(send_only)]\nstruct CallerFrame{", 1),
    (OS + "🧠️neural/⚙️engine/⏱️evaluation/🧩️function/🦀️.rs", "let mut answers", 1),
    (OS + "🌊️flow/🖍️drawing/📐️affine-path-geometry/🦀️.rs", "segment.clone()", 4),
    (OS + "♾️infinite/🌍️world/🎛️host/🎬️render/🦀️.rs", "fit_export_depth", 1),
    (OS + "🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📬️store-owners-batch-fold-and-history/🦀️.rs", "transaction.as_ref().cloned().unwrap_or_else", 1),
    (OS + "🔌️plugin/🦀️.rs", "NaturalFileNotice", 1),
    (OS + "🌊️flow/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🏷️widget-labels-and-io-ports/🦀️.rs", "port.id != synapse.", 2),
    (OS + "🌊️flow/🔗️artifact-nodes/🎛️controls/🦀️.rs", "{DslValue, FromValue, ToValue}", 1),
    ("✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml", "[workspace.dependencies.semio-os-flow-preview]", 1),
    (OS + "🌊️flow/🖥️host/🧾️node-facts/🦀️.rs", "cardinality_text(&spec.cardinality)", 1),
    (OS + "🔌️plugin/👥️peer/🦀️.rs", "PeerPresence { color, surface, interaction, label }", 1),
    (OS + "🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/🦀️.rs", "artifact_persisted_binary_operation", 1),
    ("🧰️framework/🔨️modules/🛠️tool-machine/🕸️node-graph-edit/🦀️.rs", "Author(NodeGraphAuthoringRow)", 1),
]
gone = [path for path, text, least in FIXES if not glob.glob(glob.escape(path)) or open(path, encoding="utf-8").read().count(text) < least]
print(*(f"replaced: {path}" for path in gone), f"{len(FIXES) - len(gone)} of {len(FIXES)} fixes in place", sep="\n")
sys.exit(bool(gone))
