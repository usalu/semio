//! 📨️ Original stock import command wire must receive through the authored command codec.
use semio_s_artifact_sourcing_curation_tests::editor::sourcing::{commands::import_stock_csv::ImportStockCsv, SourcingCurationCommand};
use semio_framework_dsl_record::receiving::DslOwnedReceivingVariants;
use semio_os_kernel::os_dsl::original_receiving::OpBinaryReceiving;

fn assert_original_receiving<T: DslOwnedReceivingVariants + OpBinaryReceiving>() {}

#[test]
fn stock_import_uses_the_real_ordinal_original_receiver() {
    assert_original_receiving::<SourcingCurationCommand>();
    let commands = [
        SourcingCurationCommand::ImportStockCsv(ImportStockCsv { payload: "Id,Availability\nbeam,4\n".into(), name: None }),
        SourcingCurationCommand::ImportStockCsv(ImportStockCsv { payload: "Id;Availability\r\nÄ;7\r\n".into(), name: Some("neutral.csv".into()) }),
    ];
    semio_os_kernel::os_dsl::original_receiving::check_receiving_round_trip(&commands).unwrap();
}
