const fs = require('node:fs'), path = require('node:path'), assert = require('node:assert/strict');
const root = '✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any';
const inputs = new Map();
function edit(relative, before, after) {
  const file = path.join(root, relative), source = inputs.has(file) ? inputs.get(file) : fs.readFileSync(file, 'utf8');
  assert.equal(source.split(before).length, 2, 'expected exactly one source guard: ' + file + ': ' + before.slice(0, 100));
  inputs.set(file, source.replace(before, after));
}
edit('🧬️schema/🔁️transfer/import-cursor.rs',
  'self.reduction = Some(semio_s_artifact_sourcing_curation_operations::mutations::change_curated_item_count(original_id, to));',
  'self.reduction = Some(if to == 0 { semio_s_artifact_sourcing_curation_operations::mutations::delete_curated_item(original_id) } else { semio_s_artifact_sourcing_curation_operations::mutations::change_curated_item_count(original_id, to) });');
const measure = '✏️editor/🎮️commands/📥️import-stock-csv/measure.rs';
edit(measure, 'SourcingMutation::ChangeObjectAvailability(_) | SourcingMutation::ChangeCuratedItemCount(_)', 'SourcingMutation::ChangeObjectAvailability(_) | SourcingMutation::ChangeCuratedItemCount(_) | SourcingMutation::DeleteCuratedItem(_)');
edit(measure, 'stock intent operation is not an availability or curated-count change', 'stock intent operation is not an availability change or curated reduction');
edit(measure, `    let (SourcingMutation::ChangeCuratedItemCount(count), SourcingMutation::ChangeObjectAvailability(availability)) = (first, second) else { return None; };
    if <SourcingMutation as protocol::Mutation<CurationSnapshot>>::sync_bounded(first) || <SourcingMutation as protocol::Mutation<CurationSnapshot>>::sync_bounded(second) { return None; }
    let first_rows = 1usize.checked_add(protocol::MutationLeaf::inverse_rows(count))?;
`, `    let SourcingMutation::ChangeObjectAvailability(availability) = second else { return None; };
    if <SourcingMutation as protocol::Mutation<CurationSnapshot>>::sync_bounded(first) || <SourcingMutation as protocol::Mutation<CurationSnapshot>>::sync_bounded(second) { return None; }
    let inverse_rows = match first {
        SourcingMutation::ChangeCuratedItemCount(count) if availability.availability > 0 && count.new_count == availability.availability => protocol::MutationLeaf::inverse_rows(count),
        SourcingMutation::DeleteCuratedItem(delete) if availability.availability == 0 => protocol::MutationLeaf::inverse_rows(delete),
        _ => return None,
    };
    let first_rows = 1usize.checked_add(inverse_rows)?;
`);
const internal = '🧬️schema/💡️inferences/🧪️tests/🔬️stock/internal.rs';
edit(internal, '    assert_eq!(stock_pair_fixed_rows(&count, &count), None);', `    assert_eq!(stock_pair_fixed_rows(&count, &count), None);
    let delete = crate::schema::mutations::delete_curated_item("beam".into());
    let zero = crate::schema::mutations::change_object_availability("beam".into(), 0);
    let zero_pair = [delete.clone(), zero.clone()];
    let generated = ArtifactStoreOneItemFootprint::for_gesture_iter::<crate::CurationSnapshot, crate::SourcingMutation>(zero_pair.iter()).unwrap();
    assert_eq!(stock_pair_fixed_rows(&delete, &zero), Some(generated.work_items));
    assert_eq!(generated.work_items, 4);
    assert_eq!(ArtifactStoreOneItemFootprint::history_growth::<crate::CurationSnapshot, crate::SourcingMutation>(zero_pair.iter()).unwrap(), 0);
    assert_eq!(stock_pair_fixed_rows(&delete, &availability), None);
    assert_eq!(stock_pair_fixed_rows(&count, &zero), None);
    assert_eq!(stock_pair_fixed_rows(&zero, &delete), None);`);
const quote = '🧬️schema/💡️inferences/🧪️tests/🔬️stock/quote.rs';
edit(quote, `#[semio_framework_async_macros::async_test]
async fn original_csv_pair_reaches_the_mounted_stock_quote() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📤️transfer/🔣️.json")).unwrap();
    let vector = &fixture["stockPairQuote"];
`, `#[semio_framework_async_macros::async_test]
async fn original_csv_pair_reaches_the_mounted_stock_quote() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📤️transfer/🔣️.json")).unwrap();
    stock_pair_quote_law(&fixture["stockPairQuote"]).await;
}

#[semio_framework_async_macros::async_test]
async fn original_zero_availability_deletes_the_curated_item_and_round_trips() {
    let vector: serde_json::Value = serde_json::from_str(include_str!("stock-zero-pair.json")).unwrap();
    stock_pair_quote_law(&vector).await;
}

async fn stock_pair_quote_law(vector: &serde_json::Value) {
`);
edit(quote, 'StockCuratedStep::Complete(StockCuratedDecision::ReduceFirst { from: 8, to: 7 }) if !reordered => break,', 'StockCuratedStep::Complete(StockCuratedDecision::ReduceFirst { from: 8, to }) if !reordered && to == after => break,');
edit(quote, 'StockAvailabilityEventStep::ReduceFirst { from: 8, to: 7 });', 'StockAvailabilityEventStep::ReduceFirst { from: 8, to: after });');
edit(quote, '    let document = stock.borrow().get().clone();\n    let envelope =', `    let document = stock.borrow().get().clone();
    let first = StockOrderedMutationPair::reduction(original);
    let second = StockOrderedMutationPair::availability(original);
    if after == 0 {
        assert_eq!(first.get(), &crate::schema::mutations::delete_curated_item("beam".into()));
        assert_eq!(second.get(), &crate::schema::mutations::change_object_availability("beam".into(), 0));
        let mut current = document.clone();
        let mut undo = Vec::new();
        for operation in [first.get(), second.get()] {
            undo.push(<crate::SourcingMutation as protocol::ColdMutation<crate::CurationSnapshot>>::inverse(operation, &current).expect("original pair inverse"));
            let diff = <crate::SourcingMutation as protocol::ColdMutation<crate::CurationSnapshot>>::diff(operation, &current);
            current = protocol::apply_diff_cold(diff.diff(), &current).expect("original pair applies");
        }
        assert!(current.curated.iter().all(|item| item.object_id != "beam"));
        assert_eq!(current.stock_extra[0].availability, 0);
        for inverses in undo.into_iter().rev() {
            for inverse in inverses {
                let diff = <crate::SourcingMutation as protocol::ColdMutation<crate::CurationSnapshot>>::diff(&inverse, &current);
                current = protocol::apply_diff_cold(diff.diff(), &current).expect("original pair inverse applies");
            }
        }
        assert_eq!(current, document);
    }
    let envelope =`);
edit(quote, 'assert_eq!(availability_column.column(&rows, csv.borrow(), ImportColumn::Availability), Some(1));', 'assert_eq!(availability_column.column(&rows, csv.borrow(), ImportColumn::Availability), Some(if after == 0 { 2 } else { 1 }));');
edit(quote, 'StockCsvRowsStep::Cell { row: 1, column, span } if column == 1 => {', 'StockCsvRowsStep::Cell { row: 1, column, span } if column == if after == 0 { 2 } else { 1 } => {');
const fixtureFile=path.join(root, '🧬️schema/💡️inferences/🧪️tests/🔬️stock/stock-zero-pair.json');
assert(!fs.existsSync(fixtureFile), 'fixture already exists');
const neutral = JSON.parse(fs.readFileSync('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/stock-availability-publication-dec29.json', 'utf8')).cases.find(c => c.name === 'zero removes curated row');
assert.deepEqual(neutral.operations, ['delete-curated', 'availability']);
inputs.set(fixtureFile, JSON.stringify({text:neutral.csv,id:'beam',version:7,before:neutral.availability,after:neutral.requested,curatedBefore:neutral.curated,workItems:4,historyBytes:0}, null, 2)+'\n');
if (process.argv.includes('--apply')) for (const [file, content] of inputs) fs.writeFileSync(file, content);
console.log((process.argv.includes('--apply') ? 'applied' : 'guarded dry run') + ': ' + [...inputs.keys()].join(', '));
