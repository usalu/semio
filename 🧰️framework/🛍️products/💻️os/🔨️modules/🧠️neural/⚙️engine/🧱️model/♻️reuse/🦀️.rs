//! ♻️ The resumable equality that decides whether a node's last result may be shared.

use crate::{Atom, Dictionary, Synapse, Tree, Value};

const VALUE_DEPTH: usize = 32;
const TREE_DEPTH: usize = 8;

fn text(offset: &mut usize, left: &str, right: &str, bytes: usize, copied: &mut usize) -> Option<bool> {
    if left.len() != right.len() {
        return Some(false);
    }
    let count = (left.len() - *offset).min(bytes);
    let same = left.as_bytes()[*offset..*offset + count] == right.as_bytes()[*offset..*offset + count];
    *offset += count;
    *copied = count;
    if !same {
        *offset = 0;
        Some(false)
    } else if *offset == left.len() {
        *offset = 0;
        Some(true)
    } else {
        None
    }
}

/// ⚖️ Compares two dictionaries one entry or text chunk at a time and skips entries both share.
#[derive(Clone, Copy, Debug, Default)]
pub struct DictionaryEquality {
    path: [usize; VALUE_DEPTH],
    depth: usize,
    offset: usize,
    keyed: bool,
}

impl DictionaryEquality {
    /// ⏱️ Advances one event reading at most `bytes`; `None` while work remains, `Some(false)` also beyond the depth bound.
    pub fn step(&mut self, left: &Dictionary, right: &Dictionary, bytes: usize, copied: &mut usize) -> Option<bool> {
        let (mut left, mut right) = (left, right);
        for rank in &self.path[..self.depth] {
            (left, right) = match (left.entry_at_rank(*rank), right.entry_at_rank(*rank)) {
                (Some((_, Value::Dictionary(left))), Some((_, Value::Dictionary(right)))) => (left, right),
                _ => return Some(false),
            };
        }
        if left.len() != right.len() {
            return Some(false);
        }
        let rank = self.path[self.depth];
        let (Some((left_key, left_value)), Some((right_key, right_value))) = (left.entry_at_rank(rank), right.entry_at_rank(rank)) else {
            if self.depth == 0 {
                return Some(true);
            }
            self.depth -= 1;
            self.advance_rank();
            return None;
        };
        if !self.keyed {
            match text(&mut self.offset, left_key, right_key, bytes, copied) {
                Some(true) => self.keyed = true,
                other => return other.filter(|same| !same),
            }
            return None;
        }
        if std::ptr::eq(left_value, right_value) {
            self.advance_rank();
            return None;
        }
        match (left_value, right_value) {
            (Value::Dictionary(_), Value::Dictionary(_)) if self.depth + 1 < VALUE_DEPTH => {
                self.depth += 1;
                self.path[self.depth] = 0;
                self.keyed = false;
                None
            }
            (Value::Atom(Atom::String(left)), Value::Atom(Atom::String(right))) => match text(&mut self.offset, left, right, bytes, copied) {
                Some(true) => {
                    self.advance_rank();
                    None
                }
                other => other,
            },
            (Value::Atom(left), Value::Atom(right)) => {
                let same = match (left, right) {
                    (Atom::Null, Atom::Null) => true,
                    (Atom::Boolean(left), Atom::Boolean(right)) => left == right,
                    (Atom::Integer(left), Atom::Integer(right)) => left == right,
                    (Atom::Decimal(left), Atom::Decimal(right)) => left.to_bits() == right.to_bits(),
                    _ => false,
                };
                if !same {
                    return Some(false);
                }
                self.advance_rank();
                None
            }
            _ => Some(false),
        }
    }

    fn advance_rank(&mut self) {
        self.path[self.depth] += 1;
        self.keyed = false;
    }
}

/// 🪆️ Compares two function definitions; a body that names another function is never proven equal.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefinitionEquality {
    path: [usize; TREE_DEPTH],
    depth: usize,
    synapse: usize,
    field: u8,
    offset: usize,
    params: DictionaryEquality,
}

impl DefinitionEquality {
    /// ⏱️ Advances one field reading at most `bytes`; `None` while work remains.
    pub fn step(&mut self, left: &Tree, right: &Tree, by_name: &str, bytes: usize, copied: &mut usize) -> Option<bool> {
        let (mut left, mut right) = (left, right);
        for index in &self.path[..self.depth] {
            (left, right) = match (left.neurons.get(*index).and_then(|neuron| neuron.tree.as_deref()), right.neurons.get(*index).and_then(|neuron| neuron.tree.as_deref())) {
                (Some(left), Some(right)) => (left, right),
                _ => return Some(false),
            };
        }
        if left.neurons.len() != right.neurons.len() || left.synapses.len() != right.synapses.len() {
            return Some(false);
        }
        let index = self.path[self.depth];
        if let (Some(a), Some(b)) = (left.neurons.get(index), right.neurons.get(index)) {
            let same = match self.field {
                0 => text(&mut self.offset, &a.id, &b.id, bytes, copied),
                1 => text(&mut self.offset, &a.kind, &b.kind, bytes, copied).map(|same| same && a.kind != by_name),
                2 => self.params.step(&a.params, &b.params, bytes, copied),
                _ => match (&a.tree, &b.tree) {
                    (None, None) => {
                        self.path[self.depth] += 1;
                        self.field = 0;
                        return None;
                    }
                    (Some(_), Some(_)) if self.depth + 1 < TREE_DEPTH => {
                        self.depth += 1;
                        self.path[self.depth] = 0;
                        self.field = 0;
                        return None;
                    }
                    _ => Some(false),
                },
            };
            return self.field_result(same);
        }
        if let (Some(a), Some(b)) = (left.synapses.get(self.synapse), right.synapses.get(self.synapse)) {
            let (a, b) = match self.field {
                0 => (&a.from, &b.from),
                1 => (&a.to, &b.to),
                2 => (&a.from_port, &b.from_port),
                _ => (&a.to_port, &b.to_port),
            };
            let same = text(&mut self.offset, a, b, bytes, copied);
            if same == Some(true) && self.field == 3 {
                self.synapse += 1;
                self.field = 0;
                return None;
            }
            return self.field_result(same);
        }
        if self.depth == 0 {
            return Some(true);
        }
        self.depth -= 1;
        self.path[self.depth] += 1;
        self.synapse = 0;
        self.field = 0;
        None
    }

    fn field_result(&mut self, same: Option<bool>) -> Option<bool> {
        match same {
            Some(true) => {
                self.field += 1;
                self.params = DictionaryEquality::default();
                None
            }
            other => other,
        }
    }
}

/// 🧷️ Compares the ports that the wires into one node fill in two documents, in document order: a wire shadows the
/// recorded literal of its port even when it delivers the value the node already had.
#[derive(Clone, Copy, Debug, Default)]
pub struct WireEquality {
    left: usize,
    right: usize,
    found: u8,
    offset: usize,
}

impl WireEquality {
    /// ⏱️ Advances one wire reading at most `bytes`; `None` while work remains.
    pub fn step(&mut self, left: &[Synapse], right: &[Synapse], node: &str, bytes: usize, copied: &mut usize) -> Option<bool> {
        if self.found < 2 {
            let (wires, rank) = if self.found == 0 { (left, &mut self.left) } else { (right, &mut self.right) };
            match wires.get(*rank) {
                Some(wire) => match text(&mut self.offset, &wire.to, node, bytes, copied) {
                    Some(true) => self.found += 1,
                    Some(false) => *rank += 1,
                    None => {}
                },
                None => self.found += 1,
            }
            return None;
        }
        match (left.get(self.left), right.get(self.right)) {
            (None, None) => Some(true),
            (Some(current), Some(former)) => match text(&mut self.offset, &current.to_port, &former.to_port, bytes, copied) {
                Some(true) => {
                    self.left += 1;
                    self.right += 1;
                    self.found = 0;
                    None
                }
                other => other,
            },
            _ => Some(false),
        }
    }
}
