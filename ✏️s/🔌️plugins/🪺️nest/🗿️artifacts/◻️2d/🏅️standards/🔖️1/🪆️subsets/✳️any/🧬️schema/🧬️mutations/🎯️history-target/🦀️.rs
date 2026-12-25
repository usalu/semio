//! 🎯️ Conflict paths borrow the ids a mutation targets.
use super::Nest2dMutation;

use semio_framework_value::{ValueError, ValueRefusalKind};
use store::ArtifactOperationTargets;

fn absent_target() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "nest2d conflict path segment is absent")
}

impl Nest2dMutation {
    fn target_segment(&self, index: usize) -> Option<&str> {
        use Nest2dMutation::*;
        match self {
            MovePlacements(op) => op.placements.get(index).map(|row| row.part_id.as_str()),
            SetPlacements(op) => op.placements.get(index).map(|row| row.part_id.as_str()),
            PinPlacements(op) => op.keys.get(index).map(|key| key.part_id.as_str()),
            UnpinPlacements(op) => op.keys.get(index).map(|key| key.part_id.as_str()),
            UnplacePlacements(op) => op.keys.get(index).map(|key| key.part_id.as_str()),
            _ if index != 0 => None,
            CreatePart(op) => Some(&op.part.id),
            DeletePart(op) => Some(&op.id),
            ChangePart(op) => Some(&op.part.id),
            CreateStock(op) => Some(&op.stock.id),
            DeleteStock(op) => Some(&op.id),
            ChangeStock(op) => Some(&op.stock.id),
            ChangeRules(_) | ReplaceContent(_) => None,
        }
    }
}

impl ArtifactOperationTargets for Nest2dMutation {
    fn len(&self) -> usize {
        match self {
            Self::MovePlacements(op) => op.placements.len(),
            Self::SetPlacements(op) => op.placements.len(),
            Self::PinPlacements(op) => op.keys.len(),
            Self::UnpinPlacements(op) => op.keys.len(),
            Self::UnplacePlacements(op) => op.keys.len(),
            _ => usize::from(self.target_segment(0).is_some()),
        }
    }

    fn segment_len(&self, index: usize) -> Result<usize, ValueError> {
        self.target_segment(index).map(str::len).ok_or_else(absent_target)
    }

    fn read_segment(&self, index: usize, offset: usize, output: &mut [u8]) -> Result<usize, ValueError> {
        let segment = self.target_segment(index).ok_or_else(absent_target)?;
        let rest = segment.as_bytes().get(offset..).ok_or_else(absent_target)?;
        let copied = output.len().min(rest.len());
        output[..copied].copy_from_slice(&rest[..copied]);
        Ok(copied)
    }
}
