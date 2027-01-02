from pathlib import Path
import difflib, hashlib

root = Path.cwd()
ticket = Path(__file__).parent
source = root / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🧵️run-job/🎟️variant/🦀️.rs"
framework_stage = (ticket / "tool-run-source-stage.py").read_text()
assert "pub fn identity(&self) -> ToolRunIdentity" in framework_stage
assert "pub fn into_parts(self) -> (ToolRunIdentity, Arc<S>)" in framework_stage
before = source.read_text()
assert "pub struct VariantTicket {" in before and "pub fn identity(&self) -> ToolRunIdentity" in before
addition = r"""
/// 🔏️ A verified Store snapshot and a queue-issued ticket with the same run identity.
pub struct VerifiedVariant {
    source: semio_plugin::plugin_app_close_prelude::semio_plugin_decl_app::tool_run_contract::VerifiedToolRunSnapshot<crate::snapshot::original::EnergyModelSnapshot>,
    ticket: VariantTicket,
}

impl VerifiedVariant {
    /// 🎫️ A mismatch returns both unchanged owners so the caller can retire them explicitly.
    pub fn bind(source: semio_plugin::plugin_app_close_prelude::semio_plugin_decl_app::tool_run_contract::VerifiedToolRunSnapshot<crate::snapshot::original::EnergyModelSnapshot>, ticket: VariantTicket) -> Result<Self, (semio_plugin::plugin_app_close_prelude::semio_plugin_decl_app::tool_run_contract::VerifiedToolRunSnapshot<crate::snapshot::original::EnergyModelSnapshot>, VariantTicket)> {
        if source.identity() != ticket.identity() { return Err((source, ticket)); }
        Ok(Self { source, ticket })
    }

    /// 📦️ Transfers the still-verified authority and ticket to the job admission owner.
    pub fn into_parts(self) -> (semio_plugin::plugin_app_close_prelude::semio_plugin_decl_app::tool_run_contract::VerifiedToolRunSnapshot<crate::snapshot::original::EnergyModelSnapshot>, VariantTicket) {
        (self.source, self.ticket)
    }
}
"""
assert "pub struct VerifiedVariant" not in before
after = before + addition
relative = source.relative_to(root)
patch = "".join(difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile="a/" + str(relative), tofile="b/" + str(relative)))
out = ticket / "🗑️generated" / "variant-source-binding.patch"
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(patch)
print("preimage sha256", hashlib.sha256(before.encode()).hexdigest())
print("patch sha256", hashlib.sha256(patch.encode()).hexdigest())
