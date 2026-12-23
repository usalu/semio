//! 📤️ puzzle5d → ply: every part's mesh at its 3d pose, composed from the stdio codecs. `IoFidelity::Lossy`; losses are returned.
use crate::standards::v1::subsets::any::io::assembly::export_snapshot_assembly;
use crate::Puzzle5dSnapshot;
use semio_s_plugin_puzzle_assembly::{AssemblyFormat, Exported};

pub fn serialize_bytes(snapshot: &Puzzle5dSnapshot) -> Result<Exported, String> {
    export_snapshot_assembly(snapshot, AssemblyFormat::Ply)
}
