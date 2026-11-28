//! ⛓️ Viewer eval chain laws: the viewer evaluation chain and status contract laws over the shared viewer harness.
#![allow(dead_code, unused_imports)]

include!("../🦀️.rs");

#[path = ".."]
mod viewer_domain {
include!("../📥️viewer-imports/🦀️.rs");
pub(crate) mod viewer_laws {
include!("../🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️unit/🧰️context/🦀️.rs");
}
}

#[path = ".."]
mod viewer_generation3d_eval_chain_tests_laws {
include!("../📥️viewer-imports/🦀️.rs");
#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️eval-chain/🦀️.rs"]
mod laws;
}

#[path = ".."]
mod viewer_generation3d_status_contract_tests_laws {
include!("../📥️viewer-imports/🦀️.rs");
#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️status-contract/🦀️.rs"]
mod laws;
}
