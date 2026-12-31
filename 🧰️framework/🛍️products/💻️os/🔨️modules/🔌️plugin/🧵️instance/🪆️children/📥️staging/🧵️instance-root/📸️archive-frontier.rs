//! 📸️ The exact native Store and child frontier for an in-call archive capture.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ArchiveFrontier {
    pub revision: [u8; 32],
    pub generation: u64,
    pub children: u64,
    pub incarnation: u64,
}

pub(super) struct ArchiveCapture {
    frontier: ArchiveFrontier,
    state: ArchiveCaptureState,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ArchiveCaptureState { Members, Store, Stale }

impl ArchiveCapture {
    pub(super) fn new(frontier: ArchiveFrontier) -> Self {
        Self { frontier, state: ArchiveCaptureState::Members }
    }

    pub(super) fn preflight(&mut self, current: ArchiveFrontier) -> bool {
        if self.state == ArchiveCaptureState::Stale || self.frontier != current {
            self.state = ArchiveCaptureState::Stale;
            return false;
        }
        self.state = ArchiveCaptureState::Store;
        true
    }

    pub(super) fn accept<T>(self, value: T, current: ArchiveFrontier) -> Result<T, T> {
        if self.state == ArchiveCaptureState::Store && self.frontier == current { Ok(value) } else { Err(value) }
    }
}

/// 📏️ Rejects an archive that cannot fit even with an empty parent history.
pub(super) fn archive_parent_minimum_fits(pack: usize, members: &[protocol::OwnedDocumentMemberPackEntry], maximum: usize) -> bool {
    protocol::channel::document_archive_encoded_len_for_parent(pack, 0, members).is_ok_and(|bytes| bytes <= maximum)
}

#[cfg(test)]
mod tests {
    use super::{ArchiveCapture, ArchiveFrontier};

    fn frontier(value: &serde_json::Value) -> ArchiveFrontier {
        let hex = value["revision"].as_str().unwrap();
        let mut revision = [0; 32];
        for (index, byte) in revision.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).unwrap();
        }
        ArchiveFrontier {
            revision,
            generation: value["generation"].as_u64().unwrap(),
            children: value["children"].as_u64().unwrap(),
            incarnation: value["incarnation"].as_u64().unwrap(),
        }
    }

    #[test]
    fn archive_frontier_matches_schema_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️archive-frontier.json")).unwrap();
        for case in cases.as_array().unwrap() {
            for pair in [None, Some((vec![1], vec![2]))] {
                let expected = (pair, vec![vec![3]]);
                let mut capture = ArchiveCapture::new(frontier(&case["before"]));
                let mut store_calls = 0;
                let result = if capture.preflight(frontier(&case["after"])) {
                    store_calls += 1;
                    capture.accept(expected.clone(), frontier(&case["after"]))
                } else {
                    Err(expected.clone())
                };
                assert_eq!(result.is_ok(), case["same"].as_bool().unwrap(), "{}", case["name"]);
                assert_eq!(store_calls, usize::from(case["same"].as_bool().unwrap()), "{}", case["name"]);
                match result {
                    Ok(value) => assert_eq!(value, expected),
                    Err(value) => assert_eq!(value, expected),
                }
                let mut capture = ArchiveCapture::new(frontier(&case["before"]));
                assert!(capture.preflight(frontier(&case["before"])));
                assert_eq!(capture.accept(expected.clone(), frontier(&case["after"])).is_ok(), case["same"].as_bool().unwrap(), "{}", case["name"]);
            }
        }
    }
    #[test]
    fn archive_capture_state_matches_neutral_laws() {
        let cases:serde_json::Value=serde_json::from_str(include_str!("🧫️archive-capture-states.json")).unwrap();
        let before=ArchiveFrontier{revision:[7;32],generation:3,children:5,incarnation:8};
        let changed=ArchiveFrontier{incarnation:9,..before};
        for case in cases.as_array().unwrap(){
            let mut capture=ArchiveCapture::new(before);
            for step in case["preflight"].as_array().unwrap(){capture.preflight(if step=="same"{before}else{changed});}
            let actual=capture.accept(vec![1,2],if case["final"]=="same"{before}else{changed});
            assert_eq!(actual.is_ok(),case["accepted"].as_bool().unwrap(),"{}",case["name"]);
            assert_eq!(actual.unwrap_or_else(|value|value),vec![1,2]);
        }
    }
    #[test]
    fn archive_preflight_rejects_unrepresentable_extents() {
        let empty = Vec::new();
        assert!(!super::archive_parent_minimum_fits(usize::MAX, &empty, usize::MAX));
        let excessive = vec![protocol::OwnedDocumentMemberPackEntry::default(); protocol::DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS + 1];
        assert!(!super::archive_parent_minimum_fits(0, &excessive, usize::MAX));
    }

    #[test]
    fn original_parent_minimum_preflight_matches_wire_bytes() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️archive-parent-minimum.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let number = |name| case[name].as_u64().unwrap() as usize;
            let members = vec![protocol::OwnedDocumentMemberPackEntry::default(); number("members")];
            let archive = protocol::DocumentArchivePack { parent_pack: vec![0; number("pack")], parent_spr: vec![0; number("spr")], members: members.clone() };
            let minimum = protocol::channel::document_archive_encoded_len_for_parent(number("pack"), 0, &members).unwrap();
            assert_eq!(minimum, number("minimum"), "{}", case["name"]);
            assert!(minimum <= protocol::encode_document_archive_bytes(&archive).unwrap().len());
            assert_eq!(super::archive_parent_minimum_fits(number("pack"), &members, number("maximum")), case["mayFit"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

}
