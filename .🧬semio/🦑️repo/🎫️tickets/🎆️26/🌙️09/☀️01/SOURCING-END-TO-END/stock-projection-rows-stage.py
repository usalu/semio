from pathlib import Path
import hashlib, sys
root = Path(__file__).parent
source = Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️stock/smoke.rs")
fixture = source.with_name("stock-projection-rows.json")
expected = "5ea34b30b53a9c87f047ca06d6ffac8e18d89be09faf1d5893505c8871c28f70"
law = r'''
#[test]
fn original_stock_command_projection_feeds_its_owned_rows() {
    use crate::editor::sourcing::commands::import_stock_csv::ImportStockCsv;
    use crate::editor::sourcing::stock_csv_original_wire::{StockCsvOriginalWire, project_stock_csv_payload};
    use semio_s_artifact_sourcing_curation_transfer::import_cursor::{StockCsvRows, StockCsvRowsStep};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll};
    use semio_framework_value_testing_allocator::observe_retirement_allocations;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("stock-projection-rows.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let command = StockCsvOriginalWire::ImportStockCsv(ImportStockCsv { payload: text.into(), name: None });
        let mut bank = stock_measure_original_driver::bank();
        let source = stock_measure_original_driver::admit(&mut bank, command.clone());
        let foreign = stock_measure_original_driver::admit(&mut bank, command);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 16384, maximum_capacity_bytes: 16384, maximum_release_bytes: 16384, maximum_depth: 64 };
        let (turn, heap) = observe_retirement_allocations(|| bank.run_outcome(grant, 16384, |effect| project_stock_csv_payload(source.borrow(), effect)));
        let (payload, progress) = turn.result.unwrap().expect("funded payload"); let _ = bank.take_admitted(); bank.post(progress, grant, heap);
        let (turn, heap) = observe_retirement_allocations(|| bank.run_outcome(grant, 16384, |effect| project_stock_csv_payload(foreign.borrow(), effect)));
        let (other, progress) = turn.result.unwrap().expect("funded foreign payload"); let _ = bank.take_admitted(); bank.post(progress, grant, heap);
        let mut rows = StockCsvRows::default();
        let (turn, heap) = observe_retirement_allocations(|| bank.run_outcome(grant, 16384, |effect| rows.bind(payload, effect)));
        let progress = turn.result.unwrap().expect("funded row binding"); let _ = bank.take_admitted(); bank.post(progress, grant, heap);
        let wrong = bank.run_outcome(grant, 16384, |effect| { let before = effect.performed_work(); let result = rows.advance(other, effect); RetainedWorkOutcome { result, work: effect.performed_work() - before } });
        assert!(wrong.result.is_err()); let _ = bank.take_admitted(); bank.post(RetainedCloneProgress::default(), grant, (0, 0));
        let mut widths = Vec::new(); let mut cells = 0usize;
        for _ in 0..10000 {
            let (turn, heap) = observe_retirement_allocations(|| bank.run_outcome(grant, 16384, |effect| { let before = effect.performed_work(); let result = rows.advance(payload, effect); RetainedWorkOutcome { result, work: effect.performed_work() - before } }));
            let (step, progress) = turn.result.unwrap(); let _ = bank.take_admitted(); bank.post(progress, grant, heap);
            match step { StockCsvRowsStep::Cell { .. } => cells += 1, StockCsvRowsStep::RecordEnd { .. } => { widths.push(cells); cells = 0; }, StockCsvRowsStep::Done => break, StockCsvRowsStep::Pending => {}, other => panic!("unexpected row: {other:?}") }
        }
        let expected: Vec<usize> = serde_json::from_value(case["widths"].clone()).unwrap(); assert_eq!(widths, expected);
        for _ in 0..10000 {
            if rows.terminal_is_empty() { break; }
            let (turn, heap) = observe_retirement_allocations(|| bank.run_outcome(grant, 16384, |effect| match rows.close_step(64, effect) { RetainedWorkPoll::Complete(turn) => RetainedWorkOutcome { result: turn.result.map(|step| step.progress()).map_err(|error| error.into_value_error()), work: turn.work }, RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(Default::default()), work } }));
            let progress = turn.result.unwrap(); let _ = bank.take_admitted(); bank.post(progress, grant, heap);
        }
        assert!(rows.terminal_is_empty());
        stock_measure_original_driver::close_source(source, &mut bank); stock_measure_original_driver::close_source(foreign, &mut bank);
    }
}
'''
if hashlib.sha256(source.read_bytes()).hexdigest() != expected: raise SystemExit("source changed; review before applying")
if fixture.exists(): raise SystemExit("fixture exists; review before applying")
if sys.argv[1:] == ["--apply"]:
    fixture.write_bytes((root / "stock-projection-rows.json").read_bytes())
    source.write_text(source.read_text() + law)
    print("applied guarded stock projection/rows law")
elif sys.argv[1:]: raise SystemExit("use --apply after the cut freezes")
else: print("dry run: anchors and fixture destination verified; no live writes")
