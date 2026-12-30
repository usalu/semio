//! 🪟️ Committed compound wall and aperture mutation vectors.
use super::Vector;

/// 🧫️ One valid atomic move and one missing-host refusal.
pub(super) const COMPOUND_VECTORS: &[Vector] = &[
    Vector {
        id: "replace-surface-with-apertures-moves-host-and-windows",
        kind: "replace-surface-with-apertures",
        before: include_str!("../../🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/✅️moves/📸️snapshot/⬅️before/🔣️.json"),
        mutation: include_str!("../../🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/✅️moves/🦠️mutation/🔣️.json"),
        after: include_str!("../../🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/✅️moves/📸️snapshot/➡️after/🔣️.json"),
        diff: include_str!("../../🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/✅️moves/🔺️diff/🔣️.json"),
        outcome: include_str!("../../🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/✅️moves/🎯️outcome/🔣️.json"),
    },
    Vector {
        id: "replace-surface-with-apertures-refuses-missing-host",
        kind: "replace-surface-with-apertures",
        before: include_str!("../../🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/⛔️missing/📸️snapshot/⬅️before/🔣️.json"),
        mutation: include_str!("../../🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/⛔️missing/🦠️mutation/🔣️.json"),
        after: include_str!("../../🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/⛔️missing/📸️snapshot/➡️after/🔣️.json"),
        diff: include_str!("../../🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/⛔️missing/🔺️diff/🔣️.json"),
        outcome: include_str!("../../🧫️fixtures/🧬️mutations/🧱️surface/🪟️compound-vertices/⛔️missing/🎯️outcome/🔣️.json"),
    },
];
