//! 🔒️ Candidate-specific presentation marker for an accepted Search row.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchPresentation {
    #[default]
    Idle,
    AwaitingCandidate,
    Candidate(u64),
    Presented(u64),
}

impl SearchPresentation {
    pub fn admit(&mut self) {
        *self = Self::AwaitingCandidate;
    }

    pub fn seal(&mut self, candidate: u64, search_closed: bool) {
        if search_closed && matches!(self, Self::AwaitingCandidate | Self::Candidate(_)) {
            *self = Self::Candidate(candidate);
        }
    }

    pub fn acknowledge(&mut self, candidate: u64) -> bool {
        if *self != Self::Candidate(candidate) {
            return false;
        }
        *self = Self::Presented(candidate);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::SearchPresentation;

    #[test]
    fn closed_candidate_requires_its_exact_successful_acknowledgement() {
        let mut marker = SearchPresentation::default();
        marker.seal(10, true);
        assert_eq!(marker, SearchPresentation::Idle);
        marker.admit();
        marker.seal(11, false);
        assert_eq!(marker, SearchPresentation::AwaitingCandidate);
        marker.seal(12, true);
        assert!(!marker.acknowledge(11));
        assert_eq!(marker, SearchPresentation::Candidate(12));
        assert!(marker.acknowledge(12));
        assert_eq!(marker, SearchPresentation::Presented(12));
        assert!(!marker.acknowledge(12));
    }

    #[test]
    fn replacement_and_new_admission_invalidate_old_candidates() {
        let mut marker = SearchPresentation::default();
        marker.admit();
        marker.seal(21, true);
        marker.seal(22, true);
        assert!(!marker.acknowledge(21));
        marker.admit();
        assert!(!marker.acknowledge(22));
        marker.seal(23, true);
        assert!(marker.acknowledge(23));
    }
}
