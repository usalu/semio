//! 🎯️ The operation targets of `move-selection`: one decimal entity id per moved object, borrowed from the payload.

use super::MoveSelection;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_energy_model_native_mutations::target::{ArtifactOperationTargets, read_unsigned, unsigned_len};

impl MoveSelection {
    fn moved(&self, index: usize) -> Result<u32, ValueError> {
        self.ids.get(index).map(|id| id.0).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "move-selection has no target at this index"))
    }
}

impl ArtifactOperationTargets for MoveSelection {
    fn len(&self) -> usize {
        self.ids.len()
    }

    fn segment_len(&self, index: usize) -> Result<usize, ValueError> {
        unsigned_len(self.moved(index)?, 0)
    }

    fn read_segment(&self, index: usize, offset: usize, output: &mut [u8]) -> Result<usize, ValueError> {
        read_unsigned(self.moved(index)?, 0, offset, output)
    }
}
