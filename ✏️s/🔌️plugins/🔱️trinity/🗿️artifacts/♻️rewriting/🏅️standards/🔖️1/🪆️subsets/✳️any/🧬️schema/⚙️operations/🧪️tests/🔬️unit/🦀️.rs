use crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::register_rewrite_rule_mutation_descriptors;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::errors::TrinityRewritingError;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::model::REWRITE_RULE_SCHEMA;
#[allow(unused_imports)]
use store::{os_store::document_materialize::create_document_envelope, os_store::store_schema::ArtifactCommand, os_store::store_schema::ArtifactEnvelope, ArtifactStore};
use crate::standards::v1::subsets::any::schema::operations::*;
use crate::standards::v1::subsets::any::schema::mutations::change_parameter_binding::change_parameter_binding;
use crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::change_rule_layout_point;
use crate::standards::v1::subsets::any::schema::mutations::edit_working_graph::edit_working_graph;
use crate::standards::v1::subsets::any::schema::mutations::edit_condition::edit_condition;
use crate::standards::v1::subsets::any::schema::mutations::remove_parameter_binding::remove_parameter_binding;
use crate::standards::v1::subsets::any::schema::mutations::remove_rule_layout_point::remove_rule_layout_point;

use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
use ::semio_os_store_test_support::{assert_document_pack_round_trip, assert_document_text_round_trip, assert_op_line_round_trip};
use protocol::os_spr::protocol_laws::{assert_mutation_diff_absorb_law, assert_mutation_inverse_law, assert_outcome_policy_matrix};
use semio_framework_graph_manifest::PropertyValue;



fn sample_rule_state() -> RewritingSnapshot {
    let mut state = crate::standards::v1::subsets::any::schema::test_support::fixture_rule_state();
    state.working_graph.name = "x \"quoted\"\nline".into();
    state.parameter_bindings.insert("count".into(), PropertyValue::Number(3.0));
    state.rule_layout.insert("a".into(), LayoutPoint::from((10.5, -20.25)));
    state
}

#[semio_framework_async_macros::async_test]
async fn op_text_round_trip_edit_condition() {
    assert_op_line_round_trip(&edit_condition::<RewriteRuleMutation>(None, None));
}

#[semio_framework_async_macros::async_test]
async fn op_text_round_trip_change_parameter_binding() {
    assert_op_line_round_trip(&change_parameter_binding::<RewriteRuleMutation>("count".into(), PropertyValue::Number(4.0)));
}

#[semio_framework_async_macros::async_test]
async fn op_text_round_trip_remove_rule_layout_point() {
    assert_op_line_round_trip(&remove_rule_layout_point::<RewriteRuleMutation>("a".into()));
}

#[semio_framework_async_macros::async_test]
async fn document_text_round_trip_rewrite_rule_store() {
    let base = sample_rule_state();
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    let mut store = new_rewrite_rule_store(create_rewrite_rule_envelope("test", base.clone()), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store");
    dispatch_rewrite_rule_mutations(&mut store, vec![edit_condition::<RewriteRuleMutation>(None, None)], &mut identity).await.unwrap();
    assert_document_text_round_trip(&store).await;
    assert_document_pack_round_trip(&store).await;
}

#[semio_framework_async_macros::async_test]
async fn op_text_parse_op_errors_on_unknown_keyword() {
    let err = <RewriteRuleMutation as protocol::OpText>::parse_op("bogus xyz").unwrap_err();
    assert!(err.message.contains("unknown mutation line"));
}

/// 🎫️ CW7 command-envelope law: proves `RewriteRuleMutation`'s `Edit` round-trips through
/// `protocol::MutationEnvelope`s.
#[semio_framework_async_macros::async_test]
async fn command_envelope_round_trip_holds_for_an_applied_operation() {
    use protocol::{ArtifactId, Edit, SchemaId};

    let base = sample_rule_state();
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    let mut store = new_rewrite_rule_store(create_rewrite_rule_envelope("test", base.clone()), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store");
    dispatch_rewrite_rule_mutations(&mut store, vec![edit_condition::<RewriteRuleMutation>(None, None)], &mut identity).await.unwrap();
    let edit: &Edit<RewriteRuleMutation> = store.envelope().vcs.edits.last().expect("dispatch must have recorded an edit");
    ::semio_os_store_test_support::assert_command_envelope_round_trip::<RewritingSnapshot, RewriteRuleMutation>(edit, &ArtifactId(store.envelope().id.clone()), &SchemaId(store.envelope().schema.clone())).await;
}

//#region 🔖️MutationLaws
#[derive(value_derive::FromValue)]
struct GroupConditions {
    mutations: Vec<GroupCondition>,
}

#[derive(value_derive::FromValue)]
struct GroupCondition {
    name: String,
    rule: crate::standards::v1::subsets::any::schema::rule::Rule,
    mutation: GroupEdit,
    #[value(default)]
    after: Option<crate::standards::v1::subsets::any::schema::rule::Rule>,
    #[value(default)]
    refused: Option<String>,
}

#[derive(value_derive::FromValue)]
#[value(rename_all = "camelCase")]
struct GroupEdit {
    group: String,
    #[value(default)]
    new_condition: Option<String>,
}

#[semio_framework_async_macros::async_test]
async fn group_condition_edits_follow_their_vectors_and_invert() {
    let vectors: GroupConditions = semio_framework_pack_json::from_json_str(include_str!("../../../🧪️tests/🌊️second-wave/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for case in vectors.mutations {
        let base = RewritingSnapshot { rule: case.rule, ..sample_rule_state() };
        let operation = edit_condition::<RewriteRuleMutation>(Some(case.mutation.group), case.mutation.new_condition);
        let outcome = protocol::ColdMutation::diff(&operation, &base);
        let codes: Vec<String> = outcome.messages().iter().map(|message| message.code.0.to_string()).collect();
        match case.after {
            Some(after) => {
                assert!(codes.is_empty(), "{}: {codes:?}", case.name);
                assert_eq!(protocol::apply_diff_cold(outcome.diff(), &base).unwrap().rule, after, "{}", case.name);
                assert_mutation_inverse_law(&base, &operation).await;
            }
            None => assert_eq!(codes, case.refused.into_iter().collect::<Vec<_>>(), "{}", case.name),
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn edit_mutations_inverse_law() {
    let base = sample_rule_state();
    assert_mutation_inverse_law(&base, &edit_working_graph::<RewriteRuleMutation>({ let mut graph = base.working_graph.clone(); graph.name = "replacement 世界".into(); graph })).await;
    assert_mutation_inverse_law(&base, &edit_condition::<RewriteRuleMutation>(None, None)).await;
}

#[semio_framework_async_macros::async_test]
async fn parameter_binding_mutations_inverse_law() {
    let base = sample_rule_state();
    assert_mutation_inverse_law(&base, &change_parameter_binding::<RewriteRuleMutation>("count".into(), PropertyValue::Number(9.0))).await;
    assert_mutation_inverse_law(&base, &change_parameter_binding::<RewriteRuleMutation>("brandNew".into(), PropertyValue::Bool(true))).await;
    assert_mutation_inverse_law(&base, &remove_parameter_binding::<RewriteRuleMutation>("count".into())).await;
    assert_mutation_inverse_law(&base, &remove_parameter_binding::<RewriteRuleMutation>("ghost".into())).await;
}

#[semio_framework_async_macros::async_test]
async fn rule_layout_point_mutations_inverse_law() {
    let base = sample_rule_state();
    assert_mutation_inverse_law(&base, &change_rule_layout_point::<RewriteRuleMutation>("a".into(), LayoutPoint::from((1.0, 2.0)))).await;
    assert_mutation_inverse_law(&base, &change_rule_layout_point::<RewriteRuleMutation>("brandNew".into(), LayoutPoint::from((0.0, 0.0)))).await;
    assert_mutation_inverse_law(&base, &remove_rule_layout_point::<RewriteRuleMutation>("a".into())).await;
    assert_mutation_inverse_law(&base, &remove_rule_layout_point::<RewriteRuleMutation>("ghost".into())).await;
}

#[semio_framework_async_macros::async_test]
async fn edit_condition_diff_absorb_law() {
    let base = sample_rule_state();
    let d1 = protocol::ColdMutation::diff(&edit_condition::<RewriteRuleMutation>(None, Some("a.name = 'one'".into())), &base).diff().clone();
    let mid = protocol::apply_diff_cold(&d1, &base).expect("valid mutation diff");
    let d2 = protocol::ColdMutation::diff(&edit_condition::<RewriteRuleMutation>(None, Some("a.name = 'two'".into())), &mid).diff().clone();
    assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

#[semio_framework_async_macros::async_test]
async fn dispatch_registers_semantic_descriptors() {
    register_rewrite_rule_mutation_descriptors(::semio_framework_schema_state::StateClass::Artifact).expect("mutation descriptor registration");
    for kind in <RewriteRuleMutation as protocol::SemanticMutation<RewritingSnapshot>>::kinds() {
        assert!(protocol::is_approved_verb(kind.verb), "verb '{}' must be in APPROVED_VERBS", kind.verb);
    }
    assert_eq!(<RewriteRuleMutation as protocol::SemanticMutation<RewritingSnapshot>>::kinds().len(), 20);
}
//#endregion 🔖️MutationLaws

//#region 🔖️OutcomeLaws
#[semio_framework_async_macros::async_test]
async fn edit_condition_outcome_obeys_the_policy_matrix() {
    let base = sample_rule_state();
    assert_outcome_policy_matrix(&base, &edit_condition::<RewriteRuleMutation>(None, Some("a.name = 'one'".into()))).await;
}

#[semio_framework_async_macros::async_test]
async fn remove_parameter_binding_outcome_obeys_the_policy_matrix() {
    let base = sample_rule_state();
    assert_outcome_policy_matrix(&base, &remove_parameter_binding::<RewriteRuleMutation>("count".into())).await;
}

#[semio_framework_async_macros::async_test]
async fn remove_parameter_binding_no_op_outcome_obeys_the_policy_matrix() {
    let base = sample_rule_state();
    assert_outcome_policy_matrix(&base, &remove_parameter_binding::<RewriteRuleMutation>("ghost".into())).await;
}

#[semio_framework_async_macros::async_test]
async fn remove_rule_layout_point_outcome_obeys_the_policy_matrix() {
    let base = sample_rule_state();
    assert_outcome_policy_matrix(&base, &remove_rule_layout_point::<RewriteRuleMutation>("a".into())).await;
}

#[semio_framework_async_macros::async_test]
async fn remove_rule_layout_point_no_op_outcome_obeys_the_policy_matrix() {
    let base = sample_rule_state();
    assert_outcome_policy_matrix(&base, &remove_rule_layout_point::<RewriteRuleMutation>("ghost".into())).await;
}
//#endregion 🔖️OutcomeLaws
