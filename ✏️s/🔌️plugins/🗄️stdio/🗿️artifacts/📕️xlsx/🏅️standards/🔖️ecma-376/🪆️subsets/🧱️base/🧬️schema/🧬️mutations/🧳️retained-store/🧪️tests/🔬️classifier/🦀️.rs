//! 🧪️ Native source classification and exact work and construction receipts.

#[path = "../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/🧪️tests/source-bank.rs"]
mod source_bank;

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::native_decoding::{NativeDecodeControl, NativeReceivingEffect, NativeReceivingEffectPoll};
use semio_framework_value_clone_source_testing::FixtureSource;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::xlsx_cell_address;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook}, vocabulary::SML_NS,
};
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use source_bank::Bank;

const TURNS: usize = 200_000;

fn route_effect(
    bank: &mut Bank,
    native: &mut NativeDecodeControl<'_>,
    (demand, work): (RetirementDemand, u64),
    mut operation: impl FnMut(&mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep>,
) -> RetainedCloneStep {
    let mut frame = NativeReceivingEffect::<ValueError>::default();
    let (fuel_before, progress_before) = {
        let wallet = bank.wallet.lock().unwrap();
        (wallet.fuel, wallet.spent)
    };
    let work_before = native.actual_work();
    let mut reported = 0;
    for _ in 0..TURNS {
        let poll = bank.run(native, |control| control.receive_effect(demand, work, &mut frame, |_, effect| operation(effect))).unwrap();
        match poll {
            NativeReceivingEffectPoll::Pending { work } => reported += work,
            NativeReceivingEffectPoll::Complete(turn) => {
                reported += turn.work;
                let step = turn.result.expect("native classifier action");
                let progress = step.progress();
                let wallet = bank.wallet.lock().unwrap();
                assert_eq!(reported, fuel_before - wallet.fuel, "each Work unit is charged once");
                assert_eq!(reported, native.actual_work() - work_before, "reported Work matches the native effect");
                assert!(reported <= u128::from(work), "classifier exceeded its Work quote");
                assert_eq!(wallet.spent, progress_before.checked_add(progress).unwrap());
                assert!(progress.copied_items <= 2 && progress.copied_bytes <= demand.copy_bytes);
                assert!(progress.retained_capacity_bytes <= demand.capacity_bytes && progress.released_bytes <= demand.release_bytes);
                return step;
            }
        }
    }
    panic!("native route effect did not settle")
}

#[test]
fn native_source_classifies_and_retires_shared_cell_routes() {
    use semio_s_artifact_stdio_xlsx_base_retained_store::{SharedCellRoute, SharedCellRouteStep};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🧭️shared-cell-route/🔣️.json")).unwrap();
    let stock = serde_json::json!({"items":10000,"itemsPerGrant":2,"copyBytes":1048576,"capacityBytes":1048576,"releaseBytes":1048576,"depth":128,"fuel":1048576});
    for case in fixture["cases"].as_array().unwrap() {
        let expected = case["route"].as_str().unwrap();
        let shared_strings = case["pool"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().into()).collect();
        let mut snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false,
            sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings,
        });
        let path = snapshot.worksheet_part_paths().into_iter().next().unwrap();
        let cell = case["cell"].as_str().unwrap();
        let sheet = format!(r#"<worksheet xmlns="{SML_NS}"><sheetData><row r="1">{cell}</row></sheetData></worksheet>"#);
        snapshot.xml_part_mut(&path).unwrap().document = xml_document_from_text(&sheet).unwrap();
        let mut address = xlsx_cell_address(&snapshot, "Sheet1", 1, 0).unwrap();
        if let Some(revision) = case["revision"].as_str() { address.revision = revision.into(); }
        let snapshot = FixtureSource::from_owner(snapshot);
        let address = FixtureSource::from_owner(address);
        let mut bank = Bank::from_stock(&stock, false);
        let mut observer = |_| true;
        let mut native = NativeDecodeControl::new(1 << 20, &mut observer);
        let mut owner = None;
        let received = route_effect(&mut bank, &mut native, SharedCellRoute::receive_quote(), |effect| {
            let outcome = SharedCellRoute::receive(snapshot.borrow(), address.borrow(), &mut owner, effect);
            if matches!(outcome.result, Ok(Some(_))) { assert_eq!(outcome.work, 2); }
            RetainedWorkOutcome {
                work: outcome.work,
                result: outcome.result.map(|progress| progress.map_or_else(|| RetainedCloneStep::Progress(Default::default()), RetainedCloneStep::Complete)),
            }
        });
        assert!(matches!(received, RetainedCloneStep::Complete(_)));
        let mut selected = None;
        let mut completed = expected == "cancelled";
        let mut maximum = 8;
        for _ in 0..TURNS {
            if completed { break }
            let route = owner.as_mut().unwrap();
            let quote = route.advance_quote(maximum).unwrap();
            let mut minimum = None;
            let turn = route_effect(&mut bank, &mut native, quote, |effect| {
                let outcome = route.advance(snapshot.borrow(), address.borrow(), maximum, effect);
                RetainedWorkOutcome { work: outcome.work, result: outcome.result.map(|step| {
                    let (result, progress) = match step {
                        SharedCellRouteStep::Progress(progress) => (None, progress),
                        SharedCellRouteStep::NeedWork(progress, work) => { minimum = Some(work); (None, progress) }
                        SharedCellRouteStep::Shared(progress) => (Some("shared"), progress),
                        SharedCellRouteStep::Other(progress) => (Some("other"), progress),
                        SharedCellRouteStep::Stale(progress) => (Some("stale"), progress),
                        SharedCellRouteStep::UnsupportedDepth(progress) => (Some("depth"), progress),
                    };
                    if let Some(result) = result { selected = Some(result); RetainedCloneStep::Complete(progress) }
                    else { RetainedCloneStep::Progress(progress) }
                }) }
            });
            if let Some(minimum) = minimum { maximum = maximum.max(minimum); }
            completed = matches!(turn, RetainedCloneStep::Complete(_));
        }
        assert!(completed, "{}", case["id"]);
        assert_eq!(selected, (expected != "cancelled").then_some(expected), "{}", case["id"]);
        for _ in 0..TURNS {
            let Some(route) = owner.as_ref() else { break };
            let quote = route.close_quote();
            route_effect(&mut bank, &mut native, quote, |effect| {
                let outcome = SharedCellRoute::close(&mut owner, effect);
                if matches!(outcome.result, Ok(_)) { assert_eq!(outcome.work, 1); }
                outcome
            });
        }
        assert!(owner.is_none(), "{}", case["id"]);
    }
}
