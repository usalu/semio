//! 🔎️ A bounded original query borrows the exact retained snapshot and link identity.
use super::LayoutSnapshot;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use store::os_store::serialization::ArtifactOriginalQueryResult;

type Answer = Result<Option<ArtifactOriginalQueryResult>, &'static str>;

/// 🔎️ The caller retains the unchanged typed snapshot and link bytes through every turn.
pub struct OriginalLinkQuery {
    source: (usize, usize, usize),
    link: (usize, usize),
    index: usize,
    found: Option<Answer>,
}
impl OriginalLinkQuery {
    pub fn new(snapshot: &LayoutSnapshot, link: &str) -> Result<Self, ValueError> {
        if link.is_empty() || link.len() > 256 || snapshot.links.len() > 4096 { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid original query extent")); }
        Ok(Self { source: (snapshot as *const _ as usize, snapshot.links.as_ptr() as usize, snapshot.links.len()), link: (link.as_ptr() as usize, link.len()), index: 0, found: None })
    }
    fn validate(&self, snapshot: &LayoutSnapshot, link: &str) -> Result<(), ValueError> {
        if self.source != (snapshot as *const _ as usize, snapshot.links.as_ptr() as usize, snapshot.links.len()) || self.link != (link.as_ptr() as usize, link.len()) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "original query source changed")); }
        Ok(())
    }
    /// 📏️ One turn examines at most one bounded identity and one fixed-width address.
    pub fn demands(&self, snapshot: &LayoutSnapshot, link: &str) -> Result<RetirementDemand, ValueError> {
        self.validate(snapshot, link)?;
        Ok(if self.is_ready() { Default::default() } else { RetirementDemand { copy_bytes: link.len() + 78, depth: 1, ..Default::default() } })
    }
    /// ⏯️ Each selected comparison is charged to its original work effect.
    pub fn step(&mut self, snapshot: &LayoutSnapshot, link: &str, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
        let result = (|| {
            let demand = self.demands(snapshot, link)?;
            if self.is_ready() { return Ok(Default::default()); }
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < 1 || effect.maximum_work_units() == 0 { return Ok(Default::default()); }
            if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "original query exceeds work authority")); }
            let candidate = &snapshot.links[self.index];
            self.index += 1;
            if candidate.id == link {
                self.found = Some(if self.found.is_some() { Err("ambiguous link identity") } else if candidate.state.as_deref() == Some("missing") { Ok(Some(ArtifactOriginalQueryResult::Missing)) } else {
                    match candidate.hash.strip_prefix("blake3:").filter(|hash| hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))) {
                        None => Err("invalid original address"),
                        Some(address) => {
                            let mut hash = [0; 32];
                            for (index, pair) in address.as_bytes().chunks_exact(2).enumerate() {
                                let digit = |byte: u8| if byte.is_ascii_digit() { byte - b'0' } else { byte - b'a' + 10 };
                                hash[index] = digit(pair[0]) << 4 | digit(pair[1]);
                            }
                            Ok(Some(ArtifactOriginalQueryResult::Available(hash)))
                        }
                    }
                });
            }
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
    }
    pub fn is_ready(&self) -> bool { self.index == self.source.2 }
    pub fn result(&self) -> Option<Answer> { self.is_ready().then_some(self.found.unwrap_or(Ok(None))) }
}
