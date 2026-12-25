use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::{applied, ctx, german, run};
use semio_s_artifact_bim_model_commands::editor::bim::commands::tag_untagged::{handle, TagUntagged, CATEGORY_UNKNOWN, NONE_UNTAGGED};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::annotation_layout::anchors::reference_point;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::TagCategory;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfigMutation;
use semio_plugin::{Effect, Emit, Fault, ViewModel};
use value_derive::FromValue;

const HOUSE: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🌿️gbxml/🏠️house/📸️snapshot/🔣️.json");
const CASES: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🔖️tag-untagged/🔣️.json");

#[derive(FromValue)]
struct Fixture {
    cases: Vec<Case>,
}

#[derive(FromValue)]
struct Case {
    storey: String,
    categories: Vec<String>,
    expected: Vec<Expected>,
}

#[derive(FromValue)]
struct Expected {
    element: String,
    category: String,
    at: Vec<f64>,
}

fn house() -> ModelSnapshot {
    from_json_str(HOUSE, JsonMemberPolicy::Reject).expect("the committed house decodes")
}

fn tag(snapshot: &ModelSnapshot, storey: &str, categories: &[String], concealed: &[String], view: Option<&ViewModel>) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let mut ctx = ctx(&[]);
    ctx.presence.storey = storey.to_string();
    ctx.concealed = concealed.to_vec();
    ctx.view = view;
    run(snapshot, |doc, cfg| handle(&TagUntagged { categories: categories.to_vec() }, doc, cfg, &mut ctx))
}

fn code(result: Result<Emit<ModelMutation, BimConfigMutation>, Fault>) -> Option<String> {
    result.err().map(|fault| fault.code.0)
}

#[semio_framework_async_macros::async_test]
async fn every_untagged_element_is_tagged_at_its_reference_point_in_one_emit() {
    let fixture: Fixture = from_json_str(CASES, JsonMemberPolicy::Reject).expect("the cases decode");
    for case in fixture.cases {
        let before = house();
        let emit = tag(&before, &case.storey, &case.categories, &[], None).expect("something is untagged");
        let after = applied(&before, &emit);
        let written: Vec<_> = emit.artifact_mutations.iter().filter_map(|mutation| match mutation { ModelMutation::CreateTag(create) => Some(&create.tag), _ => None }).collect();
        assert_eq!(written.len(), case.expected.len(), "{} {:?}", case.storey, case.categories);
        for (found, expected) in written.iter().zip(&case.expected) {
            assert_eq!(found.element, expected.element, "{}", case.storey);
            let read = match expected.category.as_str() { "Number" => TagCategory::Number, "Type" => TagCategory::Type, _ => TagCategory::Name };
            assert_eq!(found.category, read, "{}", expected.element);
            let origin = reference_point(&after, &found.element).expect("a tagged element has a reference point");
            assert!((origin.x + found.offset.x - expected.at[0]).abs() < 1e-8 && (origin.y + found.offset.y - expected.at[1]).abs() < 1e-8, "{}: {:?} is not {:?}", expected.element, origin, expected.at);
        }
        assert_eq!(code(tag(&after, &case.storey, &case.categories, &[], None)), Some(NONE_UNTAGGED.to_string()), "a second run has nothing to do");
    }
}

#[semio_framework_async_macros::async_test]
async fn hidden_elements_are_left_alone_and_the_count_is_reported_in_the_language_of_the_view() {
    let walls = vec!["walls".to_string()];
    let all = tag(&house(), "st-basement", &walls, &[], None).expect("walls to tag");
    let german = german();
    let emit = tag(&house(), "st-basement", &walls, &["w-b-bay".to_string()], Some(&german)).expect("walls to tag");
    assert_eq!(emit.artifact_mutations.len() + 1, all.artifact_mutations.len());
    let count = emit.artifact_mutations.len();
    assert!(matches!(emit.effects.as_slice(), [Effect::Notify { message }] if *message == format!("{count} Kennzeichnungen gesetzt.")), "{:?}", emit.effects);
}

#[semio_framework_async_macros::async_test]
async fn a_model_without_a_style_gets_one_first_and_an_unknown_category_is_refused() {
    let mut bare = house();
    bare.tags.cold_clear();
    bare.annotation_styles.cold_clear();
    let emit = tag(&bare, "st-ground", &[], &[], None).expect("something is untagged");
    assert!(matches!(emit.artifact_mutations.first(), Some(ModelMutation::CreateAnnotationStyle(_))));
    applied(&bare, &emit);
    assert_eq!(code(tag(&bare, "st-ground", &["furniture".to_string()], &[], None)), Some(CATEGORY_UNKNOWN.to_string()));
}
