//! 🧭️ The typed outcome of a finished eigen solve, from the language-agnostic vector `🧭️eigen-outcome`: the reference engine tells no load, tension dominated, not converged and an index beyond the available modes apart deterministically, and every outcome survives its carrier.
use super::*;
use semio_s_fem_sparse::Coo;
use semio_s_fem_sparse_ldlt::ldlt_factor;

fn diagonal(values: &serde_json::Value) -> Coo {
    let values = values.as_array().unwrap();
    let mut coo = Coo::new(values.len());
    for (index, value) in values.iter().enumerate() {
        let value = value.as_f64().unwrap();
        if value != 0.0 { coo.add(index, index, value); }
    }
    coo
}

/// 🧭️ LAW: every pencil of the vector ends in the typed outcome the vector names, with the stated count of available modes, under the interactive bounds (iteration bound, 64-column subspace ceiling).
#[test]
fn the_reference_engine_reports_the_typed_outcome_of_every_vector_pencil() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧭️eigen-outcome/🔣️.json")).unwrap();
    for case in corpus["pencils"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (k, b) = (diagonal(&case["stiffnessDiagonal"]), diagonal(&case["rightDiagonal"]));
        let n = k.n;
        let factor = ldlt_factor(&k.to_csc_sym_upper()).unwrap();
        let outcome = subspace_outcome(&factor, &b.to_csr(), n, case["requested"].as_u64().unwrap() as usize, case["maxIterations"].as_u64().unwrap() as usize, case["index"].as_u64().unwrap() as usize, case["geometric"].as_bool().unwrap());
        assert_eq!(outcome.code(), case["expectedCode"].as_str().unwrap(), "{name}: {outcome:?}");
        if let Some(available) = case.get("expectedAvailable") {
            assert_eq!(outcome.available(), available.as_u64().map(|value| value as usize), "{name}: available modes");
        }
    }
}

/// 🧭️ LAW: the carrier an unsolved outcome travels in (a result scalar) reads back as the same outcome and the same count, and a positive eigenvalue reads back as solved.
#[test]
fn every_unsolved_outcome_survives_its_carrier() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧭️eigen-outcome/🔣️.json")).unwrap();
    for case in corpus["carriers"].as_array().unwrap() {
        let outcome = EigenOutcome::from_carrier(case["carrier"].as_f64().unwrap());
        assert_eq!(outcome.code(), case["code"].as_str().unwrap(), "{}", case["name"]);
        assert_eq!(outcome.carrier(), case["carrier"].as_f64().unwrap(), "{}", case["name"]);
        if !case["available"].is_null() { assert_eq!(outcome.available(), case["available"].as_u64().map(|value| value as usize), "{}", case["name"]); }
    }
    assert_eq!(EigenOutcome::from_carrier(251.862), EigenOutcome::Solved);
}
