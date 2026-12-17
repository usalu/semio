//! 🔐️ Exact identity resolution for authored footprint vertices and directed edges.

/// 🌱️ Visits one vertex per step for birth through the original authoring authority.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IdentityBirthCursor {
    ring: usize,
    vertex: usize,
}

impl IdentityBirthCursor {
    /// 📍️ Returns the next ring and vertex without minting or allocating an identity.
    pub fn position(&self, ring_count: usize) -> Option<(usize, usize)> {
        (self.ring < ring_count).then_some((self.ring, self.vertex))
    }

    /// ⏭️ Advances once after the caller has retained the identity minted for this position.
    pub fn advance(&mut self, ring_count: usize, vertex_count: usize) -> bool {
        if self.ring >= ring_count || vertex_count < 3 || self.vertex >= vertex_count { return false; }
        self.vertex += 1;
        if self.vertex == vertex_count { self.ring += 1; self.vertex = 0; }
        true
    }
}

/// 🔎️ Finds a vertex only when its persistent identity appears exactly once.
pub fn vertex_position<S: AsRef<str>>(rings: &[Vec<S>], identity: &str) -> Option<(usize, usize)> {
    let Some(digest) = identity.strip_prefix("v-") else { return None };
    if digest.len() != 16 || !digest.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) { return None; }
    let mut found = None;
    for (ring, points) in rings.iter().enumerate() {
        for (index, point) in points.iter().enumerate() {
            if point.as_ref() == identity {
                if found.is_some() { return None; }
                found = Some((ring, index));
            }
        }
    }
    found
}

/// 📐️ Finds a directed edge only when both endpoint identities are unique and still adjacent.
pub fn edge_position<S: AsRef<str>>(rings: &[Vec<S>], start: &str, end: &str) -> Option<(usize, usize)> {
    if start == end { return None; }
    let (ring, index) = vertex_position(rings, start)?;
    let (other_ring, other_index) = vertex_position(rings, end)?;
    let points = rings.get(ring)?;
    (points.len() >= 3 && ring == other_ring && (index + 1) % points.len() == other_index).then_some((ring, index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_survives_index_changes_and_undo_but_not_removed_or_split_edges() {
        let [a, b, c, d, e, f, g, x] = ["v-0000000000000001", "v-0000000000000002", "v-0000000000000003", "v-0000000000000004", "v-0000000000000005", "v-0000000000000006", "v-0000000000000007", "v-0000000000000008"];
        let original: Vec<Vec<&str>> = include_str!("🧪️original.json").trim().split("],[").map(|ring| ring.split('"').skip(1).step_by(2).collect()).collect();
        assert_eq!(original, vec![vec![a, b, c, d], vec![e, f, g]]);
        let inserted = vec![vec![a, x, b, c, d], vec![e, f, g]];
        assert_eq!(vertex_position(&original, c), Some((0, 2)));
        assert_eq!(vertex_position(&inserted, c), Some((0, 3)));
        assert_eq!(edge_position(&original, a, b), Some((0, 0)));
        assert_eq!(edge_position(&inserted, a, b), None);
        assert_eq!(edge_position(&original, a, b), Some((0, 0)));
        let removed = vec![vec![a, b, d], vec![e, f, g]];
        assert_eq!(vertex_position(&removed, c), None);
        assert_eq!(vertex_position(&original, c), Some((0, 2)));
        let replacement = vec![vec![a, b, x, d], vec![e, f, g]];
        assert_eq!(vertex_position(&replacement, c), None);
        assert_eq!(edge_position(&replacement, b, c), None);
    }

    #[test]
    fn identity_refuses_duplicates_and_cross_ring_edges() {
        let [a, b, c, d, e] = ["v-0000000000000001", "v-0000000000000002", "v-0000000000000003", "v-0000000000000004", "v-0000000000000005"];
        let duplicate = vec![vec![a, b, c], vec![a, d, e]];
        assert_eq!(vertex_position(&duplicate, a), None);
        assert_eq!(edge_position(&duplicate, a, b), None);
        assert_eq!(edge_position(&duplicate, b, d), None);
        assert_eq!(edge_position(&duplicate, b, b), None);
        assert_eq!(vertex_position(&duplicate, "invalid"), None);
    }

    #[test]
    fn identity_birth_visits_exactly_one_authored_vertex_per_step() {
        let mut cursor = IdentityBirthCursor::default();
        let mut positions = Vec::new();
        while let Some((ring, vertex)) = cursor.position(2) {
            positions.push((ring, vertex));
            assert!(cursor.advance(2, [4, 3][ring]));
        }
        assert_eq!(positions, vec![(0, 0), (0, 1), (0, 2), (0, 3), (1, 0), (1, 1), (1, 2)]);
        assert!(!cursor.advance(2, 3));
        assert!(!IdentityBirthCursor::default().advance(1, 2));
    }
}
