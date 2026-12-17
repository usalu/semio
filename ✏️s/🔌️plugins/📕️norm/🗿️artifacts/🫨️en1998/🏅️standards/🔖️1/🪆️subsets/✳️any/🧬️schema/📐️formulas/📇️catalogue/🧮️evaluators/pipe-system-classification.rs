//! 🛣️ Above-ground pipeline system classifications under EN 1998-4 §5.1(4)P–(5)P.

#[derive(Debug, PartialEq, Eq)]
pub enum Assessment {
    OutsideScope,
    Unconfirmed,
    ConflictingEvidence,
    SingleLine,
    RedundantNetwork,
    NetworkReview,
}

/// 🧭️ Classifies the mechanical dependence and consequences common to §§5.1 and 6.1.
pub fn line_relation(influence: &str, consequences: &str) -> LineRelation {
    match (influence, consequences) {
        ("independent", "line-only") => LineRelation::Single,
        ("dependent", _) | (_, "broader") => LineRelation::Network,
        _ => LineRelation::Unconfirmed,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineRelation {
    Single,
    Network,
    Unconfirmed,
}

/// 🪢️ Distinguishes confirmed single lines and redundant networks using the documented system boundary.
pub fn classify(scope: &str, reference: &str, influence: &str, consequences: &str, redundancy: &str, redundancy_reference: &str) -> Assessment {
    if scope == "outside" {
        return Assessment::OutsideScope;
    }
    if scope != "above-ground" || reference.trim().is_empty() {
        return Assessment::Unconfirmed;
    }
    let network = redundancy == "demonstrated" && !redundancy_reference.trim().is_empty();
    match (line_relation(influence, consequences), network) {
        (LineRelation::Single, true) => Assessment::ConflictingEvidence,
        (LineRelation::Single, false) => Assessment::SingleLine,
        (_, true) => Assessment::RedundantNetwork,
        (LineRelation::Network, false) => Assessment::NetworkReview,
        (LineRelation::Unconfirmed, false) => Assessment::Unconfirmed,
    }
}
