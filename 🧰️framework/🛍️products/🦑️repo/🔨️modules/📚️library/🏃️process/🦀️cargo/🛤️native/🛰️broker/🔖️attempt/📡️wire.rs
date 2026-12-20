use super::digest;

pub(crate) const REFUSAL: &str = r#"{"v":1,"op":"growth-refused","reason":"unit-authority"}"#;
pub(crate) const GROWTH_UNAVAILABLE: &str = r#"{"v":1,"op":"growth-refused","reason":"unqualified-growth"}"#;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Operation {
    GrowthAttach,
    GrowthDetach,
}

pub(crate) struct Frame {
    pub(crate) op: Operation,
    pub(crate) attempt: u64,
    pub(crate) source_digest: String,
    pub(crate) local_input_key: String,
}

impl Frame {
    pub(crate) fn attached(&self) -> String {
        acknowledge("growth-attached", self.attempt, &self.source_digest, &self.local_input_key)
    }

    pub(crate) fn verified_shape(v: u8, op: &str, attempt: u64, source_digest: String, local_input_key: String) -> Option<Self> {
        let op = match op {
            "growth-attach" => Operation::GrowthAttach,
            "growth-detach" => Operation::GrowthDetach,
            _ => return None,
        };
        (v == 1 && (1..=9_007_199_254_740_991).contains(&attempt) && digest(&source_digest) && digest(&local_input_key)).then_some(Self { op, attempt, source_digest, local_input_key })
    }
}

pub(super) fn acknowledge(op: &'static str, attempt: u64, source: &str, input: &str) -> String {
    format!(r#"{{"v":1,"op":"{op}","attempt":{attempt},"sourceDigest":"{source}","localInputKey":"{input}"}}"#)
}
