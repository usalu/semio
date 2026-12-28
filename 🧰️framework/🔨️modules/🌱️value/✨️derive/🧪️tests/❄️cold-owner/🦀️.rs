//! ❄️ Derived owners quote their cold release as the exact sum of their fields' heap bytes.
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value_retained_clone::*;
#[path="../../../🧬️retained-clone/🧬️contract/🧪️tests/⏱️effect/🦀️.rs"]
mod effect;

#[derive(semio_framework_value_derive::RetireOwned)]
struct Row { id: String, label: Option<String>, origin: [f64; 3], tag: (String, u8) }

#[derive(semio_framework_value_derive::RetireOwned)]
enum Operation { Create(Row), Rename { id: String, to: String }, Clear, Nested(Box<Row>) }

#[derive(semio_framework_value_derive::RetireOwned)]
struct Owning { rows: Vec<String> }

fn text(value: &str) -> String { let mut text = String::with_capacity(value.len() + 5); text.push_str(value); text }

fn row(law: &serde_json::Value, label: bool) -> Row {
    let origin = law["origin"].as_array().unwrap();
    let tag = law["tag"].as_array().unwrap();
    Row {
        id: text(law["id"].as_str().unwrap()),
        label: label.then(|| text(law["label"].as_str().unwrap())),
        origin: [origin[0].as_f64().unwrap(), origin[1].as_f64().unwrap(), origin[2].as_f64().unwrap()],
        tag: (text(tag[0].as_str().unwrap()), tag[1].as_u64().unwrap() as u8),
    }
}

#[test]
fn derived_struct_enum_and_boxed_owners_quote_the_sum_of_their_string_capacities() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/❄️cold-owner/🔣️.json")).unwrap();
    let full = row(&law["row"], true);
    let expected = full.id.capacity() + full.label.as_ref().unwrap().capacity() + full.tag.0.capacity();
    assert_eq!(full.retirement_cold_bytes(), Some(expected));
    let bare = row(&law["row"], false);
    assert_eq!(bare.retirement_cold_bytes(), Some(bare.id.capacity() + bare.tag.0.capacity() + law["emptyLabelBytes"].as_u64().unwrap() as usize));
    let rename = Operation::Rename { id: text(law["rename"]["id"].as_str().unwrap()), to: text(law["rename"]["to"].as_str().unwrap()) };
    let Operation::Rename { id, to } = &rename else { unreachable!() };
    assert_eq!(rename.retirement_cold_bytes(), Some(id.capacity() + to.capacity()));
    assert_eq!(Operation::Clear.retirement_cold_bytes(), Some(0));
    let inner = row(&law["row"], true);
    let inner_bytes = inner.retirement_cold_bytes().unwrap();
    assert_eq!(Operation::Create(inner).retirement_cold_bytes(), Some(inner_bytes));
    let boxed = Operation::Nested(Box::new(row(&law["row"], true)));
    assert_eq!(boxed.retirement_cold_bytes(), Some(inner_bytes + std::mem::size_of::<Row>()));
}

#[test]
fn a_cold_release_drops_the_owner_at_once_and_returns_the_quoted_bytes() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/❄️cold-owner/🔣️.json")).unwrap();
    assert!(law["coldRelease"].as_bool().unwrap());
    let value = row(&law["row"], true);
    let quote = value.retirement_cold_bytes().unwrap();
    assert_eq!(value.retirement_cold_release().ok(), Some(quote));
}

#[test]
fn owners_holding_collections_of_drop_owning_elements_are_cold_only_within_the_bounded_walk() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/❄️cold-owner/🔣️.json")).unwrap();
    let rows = law["collectionOfOwners"].as_array().unwrap().iter().map(|value| text(value.as_str().unwrap())).collect::<Vec<_>>();
    let expected = rows.iter().map(String::capacity).sum::<usize>() + rows.capacity() * std::mem::size_of::<String>();
    let owning = Owning { rows };
    assert_eq!(owning.retirement_cold_bytes(), Some(expected));
    assert_eq!(owning.retirement_cold_release().ok(), Some(expected));
    let wide = Owning { rows: (0..=law["coldElementScan"].as_u64().unwrap()).map(|index| text(&index.to_string())).collect() };
    assert_eq!(wide.retirement_cold_bytes(), None);
    assert!(wide.retirement_cold_release().is_err());
}

struct Ladder<T:RetireOwned>(T);
impl<T:RetireOwned> RetireOwned for Ladder<T>{type RetirementCursor=T::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{self.0.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.0.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{T::controlled_retirement_supported()}}

#[derive(semio_framework_value_derive::RetireOwned)]
struct Mixed<A:RetireOwned,B:RetireOwned,C:RetireOwned>{label:A,tag:B,wide:C}

fn drain<T:RetireOwned>(value:T)->(usize,usize){
    let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new(value).map_err(|(error,_)|error).unwrap();
    let (mut items,mut net)=(0usize,0isize);
    for turn in 0..4000{
        if owner.terminal_is_empty(){return (items,net as usize)}
        assert!(turn<3999,"retirement stalled");
        let demand=owner.selected_demand(4096).unwrap();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
        let progress=effect::driven(grant,|e|owner.step(4096,e)).0.result.unwrap().progress();
        assert!(progress.fits(grant));
        items+=progress.copied_items;net+=progress.released_bytes as isize-progress.retained_capacity_bytes as isize;
    }
    panic!("retirement did not terminate")
}

#[test]
fn cold_fields_of_a_laddered_owner_retire_in_one_item_each_and_release_the_same_heap() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/❄️cold-owner/🔣️.json")).unwrap();
    let wide = |count: u64| (0..count).map(|index| text(&index.to_string())).collect::<Vec<_>>();
    let count = law["coldElementScan"].as_u64().unwrap() + 1;
    let cold = Mixed { label: text(law["row"]["id"].as_str().unwrap()), tag: 7u64, wide: wide(count) };
    let laddered = Mixed { label: Ladder(text(law["row"]["id"].as_str().unwrap())), tag: Ladder(7u64), wide: wide(count) };
    assert_eq!(cold.retirement_cold_bytes(), None);
    let (cold_items, cold_released) = drain(cold);
    let (ladder_items, ladder_released) = drain(laddered);
    assert_eq!(cold_released, ladder_released, "the net heap released is the same whichever way a field retires");
    assert!(cold_items + 2 * law["coldFields"].as_u64().unwrap() as usize <= ladder_items, "{cold_items} cold-field items against {ladder_items} laddered items");
}

#[derive(semio_framework_value_derive::RetireOwned)]
#[retire_owned(recursive)]
enum RecursiveAttribute { Invalid, Index(usize), Text(String), Array(Vec<Self>), Object(Vec<(String, usize)>) }

#[test]
fn recursive_self_fields_retire_through_the_generated_cursor() {
    let value = RecursiveAttribute::Array(vec![RecursiveAttribute::Text(text("name")), RecursiveAttribute::Array(vec![RecursiveAttribute::Invalid, RecursiveAttribute::Index(3), RecursiveAttribute::Object(vec![(text("key"), 7)])])]);
    assert!(RecursiveAttribute::controlled_retirement_supported());
    assert_eq!(RecursiveAttribute::retirement_element_copy_bytes(), 0);
    let expected = value.retirement_cold_bytes().unwrap();
    assert_eq!(drain(value).1, expected);
    let mut deep = RecursiveAttribute::Invalid;
    for _ in 0..70 { deep = RecursiveAttribute::Array(vec![deep]); }
    assert!(deep.retirement_ready());
    assert_eq!(deep.retirement_cold_bytes(), None);
    assert!(drain(deep).0 > 0);
}
