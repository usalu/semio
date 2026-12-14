mod store { pub mod os_store { pub mod serialization {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ArtifactOriginalQueryResult { Missing, Available([u8;32]) }
}}}
use store::os_store::serialization::ArtifactOriginalQueryResult::*;
struct ImageLink { id: String, state: Option<String> }
struct LayoutSnapshot { links: Vec<ImageLink> }
fn layout_original_link_query(link: &ImageLink) -> Result<store::os_store::serialization::ArtifactOriginalQueryResult, &'static str> {
    Ok(if link.state.as_deref() == Some("missing") { Missing } else { Available([0;32]) })
}
#[derive(Default)]
struct LayoutOriginalQueryCursor {
    position: usize,
    offset: usize,
    matched: Option<usize>,
    result: Option<Option<store::os_store::serialization::ArtifactOriginalQueryResult>>,
}
enum LayoutOriginalQueryAdvance {
    Skip,
    Prefix(usize),
    Match,
    Resolve,
    Refuse(&'static str),
}

impl LayoutOriginalQueryCursor {
    fn plan(&self, snapshot: &LayoutSnapshot, link: &str, fuel: u64) -> Option<(u64, LayoutOriginalQueryAdvance)> {
        use LayoutOriginalQueryAdvance::*;
        if fuel == 0 || self.result.is_some() { return None; }
        if link.is_empty() || link.len() > 256 { return Some((1, Refuse("invalid link identity"))); }
        if snapshot.links.len() > 4096 { return Some((1, Refuse("link query exceeds bounded scan"))); }
        let Some(item) = snapshot.links.get(self.position) else {
            let work = if self.matched.is_some_and(|index| snapshot.links[index].state.as_deref() != Some("missing")) { 160 } else { 1 };
            return (fuel >= work).then_some((work, Resolve));
        };
        if item.id.len() != link.len() { return Some((1, Skip)); }
        let end = (self.offset + fuel.min(64) as usize).min(link.len());
        if end <= self.offset { return Some((1, Refuse("invalid link query cursor"))); }
        let expected = &link.as_bytes()[self.offset..end];
        let candidate = &item.id.as_bytes()[self.offset..end];
        if let Some(mismatch) = candidate.iter().zip(expected).position(|(actual, wanted)| actual != wanted) {
            return Some((mismatch as u64 + 1, Skip));
        }
        let next = if end < link.len() { Prefix(end) }
            else if self.matched.is_some() { Refuse("ambiguous link identity") }
            else { Match };
        Some(((end - self.offset) as u64, next))
    }

    fn advance(&mut self, snapshot: &LayoutSnapshot, next: LayoutOriginalQueryAdvance) -> Result<(), &'static str> {
        use LayoutOriginalQueryAdvance::*;
        match next {
            Skip | Match => {
                if matches!(next, Match) { self.matched = Some(self.position); }
                self.position += 1;
                self.offset = 0;
            }
            Prefix(end) => self.offset = end,
            Resolve => self.result = Some(self.matched.map(|index| crate::layout_original_link_query(&snapshot.links[index])).transpose()?),
            Refuse(message) => return Err(message),
        }
        Ok(())
    }
}

const VECTORS: &[(&str, &[&str], &str, &str, usize, u64)] = &[
(r###"same-prefix-exact"###,&[r###"page-10"###,r###"page-11"###,r###"page-12"###],r###"page-11"###,r###"missing"###,0,22),
(r###"prefix-is-not-identity"###,&[r###"page-100"###,r###"page-101"###],r###"page-10"###,r###"absent"###,0,3),
(r###"ambiguous"###,&[r###"page-11"###,r###"page-11"###],r###"page-11"###,r###"ambiguous"###,0,14),
(r###"foreign"###,&[r###"page-11"###],r###"page-12"###,r###"absent"###,0,8),
(r###"utf8-across-comparison-chunks"###,&[r###"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxébbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"###,r###"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxèbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"###],r###"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxèbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"###,r###"missing"###,0,198),
(r###"late-mismatch-after-equal-chunks"###,&[r###"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac"###,r###"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaad"###],r###"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab"###,r###"absent"###,9,387),
(r###"duplicate-after-long-separated-prefix"###,&[r###"éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé"###,r###"éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééè"###,r###"éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé"###],r###"éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé"###,r###"ambiguous"###,12,768),
(r###"early-mismatch-costs-one-byte"###,&[r###"baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"###],r###"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"###,r###"absent"###,2,2),
];
#[test]
fn exact_vectors_hold_at_each_work_limit() {
    for &(id, links, query, expected, visits_at_64, expected_work) in VECTORS {
        let snapshot = LayoutSnapshot { links: links.iter().map(|id| ImageLink { id: id.to_string(), state: Some("missing".into()) }).collect() };
        for fuel in [1, 2, 7, 64, 128] {
            let mut cursor = LayoutOriginalQueryCursor::default();
            let (mut result, mut count, mut charged) = (None, 0, 0);
            while count < 2048 {
                count += 1;
                let (work, next) = cursor.plan(&snapshot, query, fuel).unwrap();
                charged += work;
                assert!(0 < work && work <= fuel.min(64));
                result = match cursor.advance(&snapshot, next) {
                    Err(_) => Some("ambiguous"),
                    Ok(()) => cursor.result.map(|item| if item.is_some() { "missing" } else { "absent" }),
                };
                if result.is_some() { break; }
            }
            assert_eq!(result, Some(expected), "{id} at {fuel}");
            assert_eq!(charged, expected_work, "{id} at {fuel}");
            if fuel >= 64 && visits_at_64 != 0 { assert_eq!(count, visits_at_64); }
        }
    }
}

#[test]
fn materializing_available_content_keeps_its_independent_work_quote() {
    let snapshot = LayoutSnapshot { links: vec![ImageLink { id: "media".into(), state: None }] };
    let mut cursor = LayoutOriginalQueryCursor::default();
    assert!(cursor.plan(&snapshot, "media", 0).is_none());
    let (work, next) = cursor.plan(&snapshot, "media", 6).unwrap();
    assert_eq!(work, 5);
    cursor.advance(&snapshot, next).unwrap();
    assert!(cursor.plan(&snapshot, "media", 159).is_none());
    let (work, next) = cursor.plan(&snapshot, "media", 160).unwrap();
    assert_eq!(work, 160);
    assert_eq!(cursor.result, None);
    cursor.advance(&snapshot, next).unwrap();
    assert_eq!(cursor.result, Some(Some(Available([0;32]))));
}
