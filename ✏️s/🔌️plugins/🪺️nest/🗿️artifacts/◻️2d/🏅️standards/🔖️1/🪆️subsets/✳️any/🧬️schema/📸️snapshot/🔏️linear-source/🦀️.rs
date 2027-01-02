//! 🔏️ Versioned identity of the authored Curve inputs.

use super::{Nest2dLinearPriority, Nest2dLinearSnapshot};
use semio_framework_hash::Sha256;

enum Section { Curve, Elements, Rules }

/// 📏️ Retains only hash state and the position in an immutable authored plan.
pub struct LinearSourcePreparation {
    hash: Option<Sha256>,
    section: Section,
    index: usize,
    part_id_bytes: usize,
}

fn number(value: f64) -> [u8; 8] {
    (if value == 0.0 { 0 } else { value.to_bits() }).to_be_bytes()
}

impl LinearSourcePreparation {
    /// 🌱️ Starts the existing versioned protocol at the first curve vertex.
    pub fn new(plan: &Nest2dLinearSnapshot) -> Self {
        let mut hash = Sha256::new();
        hash.update(b"semio.nest.linear.v2\0");
        hash.update(&(plan.curve.len() as u64).to_be_bytes());
        Self { hash: Some(hash), section: Section::Curve, index: 0, part_id_bytes: 0 }
    }

    /// ⏱️ Charges one unit per vertex, ID span, or section transition. Keep the plan unchanged.
    pub fn advance(&mut self, plan: &Nest2dLinearSnapshot, budget: usize) -> Option<String> {
        for _ in 0..budget {
            let hash = self.hash.as_mut()?;
            match self.section {
                Section::Curve => match plan.curve.get(self.index) {
                    Some(vertex) => {
                        for coordinate in vertex { hash.update(&number(*coordinate)); }
                        self.index += 1;
                    }
                    None => {
                        hash.update(&(plan.elements.len() as u64).to_be_bytes());
                        self.section = Section::Elements;
                        self.index = 0;
                    }
                },
                Section::Elements => match plan.elements.get(self.index) {
                    Some(element) => {
                        let id = element.part_id.as_bytes();
                        if self.part_id_bytes == 0 { hash.update(&(id.len() as u64).to_be_bytes()); }
                        let end = id.len().min(self.part_id_bytes + 1_024);
                        hash.update(&id[self.part_id_bytes..end]);
                        self.part_id_bytes = end;
                        if end < id.len() { continue; }
                        hash.update(&element.copy.to_be_bytes());
                        for point in [element.start, element.end] {
                            for coordinate in point { hash.update(&number(coordinate)); }
                        }
                        if let Some(distance) = element.pinned_distance {
                            hash.update(&[1]);
                            hash.update(&number(distance));
                        } else { hash.update(&[0]); }
                        self.part_id_bytes = 0;
                        self.index += 1;
                    }
                    None => self.section = Section::Rules,
                },
                Section::Rules => {
                    hash.update(&number(plan.gap));
                    hash.update(&[match plan.priority {
                        Nest2dLinearPriority::Input => 0,
                        Nest2dLinearPriority::LongestFirst => 1,
                        Nest2dLinearPriority::ShortestFirst => 2,
                    }]);
                    return Some(format!("linear-v2:{}", semio_framework_hash::hex_lower(&self.hash.take()?.finalize())));
                }
            }
        }
        None
    }
}

/// 🔐️ Returns the same versioned identity for synchronous schema operations.
pub fn linear_source_identity(plan: &Nest2dLinearSnapshot) -> String {
    let mut preparation = LinearSourcePreparation::new(plan);
    loop {
        if let Some(identity) = preparation.advance(plan, usize::MAX) { return identity; }
    }
}

/// 🛡️ Identifies the target geometry independently of the Curve inventory.
pub fn linear_curve_identity(curve: &[[f64; 2]]) -> String {
    let mut hash = Sha256::new();
    hash.update(b"semio.nest.curve.v1\0");
    hash.update(&(curve.len() as u64).to_be_bytes());
    for point in curve { for coordinate in point { hash.update(&number(*coordinate)); } }
    format!("curve-v1:{}", semio_framework_hash::hex_lower(&hash.finalize()))
}

/// 🛡️ Identifies a group's copy membership and one authored coordinate.
pub fn linear_group_coordinate_identity(plan: &Nest2dLinearSnapshot, id: &str, axis: u8) -> Option<String> {
    if axis >= 4 { return None; }
    let mut rows: Vec<_> = plan.elements.iter().filter(|row| row.part_id == id).collect();
    if rows.is_empty() { return None; }
    rows.sort_by_key(|row| row.copy);
    let mut hash = Sha256::new();
    hash.update(b"semio.nest.curve-group.v1\0");
    hash.update(&(id.len() as u64).to_be_bytes()); hash.update(id.as_bytes()); hash.update(&[axis]);
    hash.update(&(rows.len() as u64).to_be_bytes());
    for row in rows {
        hash.update(&row.copy.to_be_bytes());
        let coordinate = match axis { 0 => row.start[0], 1 => row.start[1], 2 => row.end[0], _ => row.end[1] };
        hash.update(&number(coordinate));
    }
    Some(format!("curve-group-v1:{}", semio_framework_hash::hex_lower(&hash.finalize())))
}
