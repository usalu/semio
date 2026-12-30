from pathlib import Path
import sqlite3
base = Path("🧰️framework/🛍️products/💻️os/🔨️modules")
owner = (base / "🏪️store/📬️one-item-owners/📥️lifted/📬️publication/🦀️.rs").read_text()
pub = (base / "🔌️plugin/🧩️composition/📬️publication/🦀️.rs").read_text()
caller = (base / "🔌️plugin/🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs").read_text()
db = sqlite3.connect(":memory:")
for method in ("receiving_close_required", "receiving_close_demand", "close_receiving_native"):
    for source in (owner, pub):
        assert db.execute("select instr(?, ?)", (source, "pub fn " + method + "(")).fetchone()[0], method
    assert method in caller, method
assert "semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl" in pub
assert "semio_framework_job::NativeRetirementDecodeControl" not in pub
for variant in ("Artifact", "Config", "Draft"):
    for method in ("receiving_close_required", "receiving_close_demand", "close_receiving_native"):
        assert "Self::" + variant + "(owner)=>owner." + method in pub, (variant, method)
for old in ("requires_receiving_recovery", "receiving_recovery_demand", "recover_receiving"):
    assert old not in caller, old
assert "with_native_retirement_receiving_value" in caller
assert "self.publication_recovery_scope" in caller
assert "pending_preparation_recovery" in owner and "receiving_fault_effect.pending_demand()" in owner
print("publication recovery routing: owner, three branches and Source custody checked")
