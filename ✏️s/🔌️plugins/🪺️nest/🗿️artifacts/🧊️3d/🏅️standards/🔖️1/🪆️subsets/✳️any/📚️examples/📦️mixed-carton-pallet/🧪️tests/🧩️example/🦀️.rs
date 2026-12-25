//! 🧪️ The committed asset IS the print of the authored problem, and nothing else.

use super::{snapshot, source, ID, PRIMARY_TEXT, SEED};
use crate::io::binary::snapshot::{decode, encode};
use crate::io::text::snapshot::{parse_dsl, print_dsl};

#[test]
fn committed_asset_is_the_print_of_the_authored_problem() {
    assert_eq!(print_dsl(&snapshot()), PRIMARY_TEXT);
}

#[test]
fn committed_asset_parses_back_to_the_authored_problem() {
    assert_eq!(parse_dsl(PRIMARY_TEXT).expect("committed asset parses"), snapshot());
}

#[test]
fn the_pack_codec_round_trips_the_same_document() {
    assert_eq!(decode(&encode(&snapshot())).expect("committed document decodes"), snapshot());
}

#[test]
fn the_document_is_well_formed_canonical_and_seeded() {
    let mut canonical = snapshot();
    canonical.canonicalize();
    assert_eq!(canonical, snapshot());
    snapshot().validate().expect("well formed");
    assert_eq!(snapshot().rules.seed, SEED);
    assert_eq!(source().id(), ID);
}
