//! 🦀️ wfc3d 1 exhaustive mutation case — Rust adapter, the SUBJECT half.
//!
//! The oracle half is `🐍️.py` beside this file, an independent Python second implementation of the same fifteen
//! kinds. This adapter replays each committed quintet the scenario's doc string addresses through this subset's
//! production codec and `Mutation` implementation (`wfc3d_mutation_report_json`) and asserts, in role, the laws of
//! `law::vector`: the applied snapshot is the committed after-snapshot, the produced delta is the committed `🔺️diff`,
//! the diagnostics are the committed `🎯️outcome`'s, the vector moves the document, and the mutation's own inverse
//! restores the before-snapshot. The parity phase then compares the snapshot it answers with the reference's. The `identity-round-trip` scenario decodes the committed
//! before-snapshot through the production JSON codec and re-encodes it; the document must survive unchanged.
//!
//! @see ../../../../../../../../🗄️stdio/🔮️oracles/⚖️law/🧬️vector/🦀️.rs

use semio_repo_test_host::Adapter;

//#region 🔖️Subject
#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{parse_json, Context, Outcome};
    use semio_repo_test_host::law::{self, vector::{self, Leaves}};
    use semio_s_artifact_wfc_3d::standards::v1::subsets::any::io::text::snapshot::{wfc3d_snapshot_json_round_trip};
    use semio_s_artifact_wfc_3d::standards::v1::subsets::any::io::text::mutations::{wfc3d_mutation_report_json};

    fn report(leaves: &Leaves) -> Result<String, String> {
        wfc3d_mutation_report_json(&leaves.before, &leaves.mutation, &leaves.after)
    }

    pub fn mutate(ctx: &Context) -> Result<Outcome, String> {
        let leaves = Leaves::read(ctx)?;
        let applied = vector::mutate(&ctx.doc_json()?.str("kind"), &report(&leaves)?, &leaves.vector(true))?;
        Ok(Outcome::with_raw(applied.to_string().into_bytes(), applied))
    }

    pub fn inverse(ctx: &Context) -> Result<Outcome, String> {
        let leaves = Leaves::read(ctx)?;
        let restored = vector::inverse(&ctx.doc_json()?.str("kind"), &report(&leaves)?).expect("valid retained mutation inverse fixture")?;
        Ok(Outcome::with_raw(restored.to_string().into_bytes(), restored))
    }

    pub fn identity_round_trip(ctx: &Context) -> Result<Outcome, String> {
        let uri = ctx.step_input_uris().into_iter().next().ok_or_else(|| "the round-trip scenario names no committed snapshot".to_string())?;
        let text = String::from_utf8(ctx.input_bytes(&uri)?).map_err(|error| format!("{uri}: {error}"))?;
        let reencoded = wfc3d_snapshot_json_round_trip(&text)?;
        let reparsed = parse_json(&reencoded)?;
        law::round_trip_preserves(&reparsed, &parse_json(&text)?)?;
        Ok(Outcome::with_raw(reencoded.into_bytes(), reparsed))
    }
}
//#endregion 🔖️Subject

//#region 🔖️Registration
/// 🧭️ Registration by Scenario Outline base id; each handler reads its kind and its vector from the row's doc
/// string; the row id names the kind, or the registered vector for a further vector of one kind. The subject half is `sut`-gated so the oracle-only build never links the subset crate.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built.subject("mutate", subject::mutate).subject("inverse", subject::inverse).subject("identity-round-trip", subject::identity_round_trip);
    built
}
//#endregion 🔖️Registration
