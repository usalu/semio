use crate::{OwnedJsonSchemaValidator, SchemaError, ValidationControl};
use semio_framework_value::DslValue;
use semio_framework_value::{OriginalRetirementFailure,retirement::{RetireOwned,controlled::ControlledRetirement},retained_clone::{RetainedCloneGrant,RetainedCloneStep}};

#[path = "../🏎️patterns/🗺️string-map/🦀️.rs"]
mod string_map;

#[test]
fn draft_seven_dependencies_match_the_shared_fixture() {
    let schema = include_str!("../🔗️dependencies/🧬️schema.json");
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🔗️dependencies/🔣️.json")).unwrap();
    let validator = OwnedJsonSchemaValidator::compile(schema).unwrap();
    for row in cases.as_array().unwrap() {
        assert_eq!(validator.is_valid_json(&row["value"].to_string()), row["valid"].as_bool().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn shared_unicode_properties_match_the_neutral_validation_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🔤️properties/🔣️.json")).unwrap();
    for row in fixture["patterns"].as_array().unwrap() {
        let schema = serde_json::json!({"type":"string","pattern":row["pattern"]});
        let matcher = OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap();
        for (field, expected) in [("valid", true), ("invalid", false)] {
            for value in row[field].as_array().unwrap() {
                assert_eq!(matcher.is_valid_json(&value.to_string()), expected, "{} for {value}", row["pattern"]);
            }
        }
    }
    for pattern in fixture["refused"].as_array().unwrap() {
        let schema = serde_json::json!({"type":"string","pattern":pattern});
        assert!(OwnedJsonSchemaValidator::compile(&schema.to_string()).is_err(), "{pattern}");
    }
}

#[path="../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod effect;
fn turn<T:RetireOwned>(owner:&mut ControlledRetirement<T>,grant:RetainedCloneGrant)->(Result<RetainedCloneStep,OriginalRetirementFailure>,(usize,usize)){let(poll,heap)=effect::with_effect(grant,1<<20,&mut None,|effect|semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.step(grant.maximum_copy_bytes,effect)));(effect::settled(poll).result,(heap.requested_bytes,heap.released_bytes))}

#[test]
fn original_compiled_validator_retires_recursive_pattern_fields_under_full_grants(){
 use semio_framework_trace::observe_heap_allocations_on_this_thread;
 let law:serde_json::Value=serde_json::from_str(include_str!("../../♻️retirement/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let schema=law["schema"].to_string();let (validator,heap)=observe_heap_allocations_on_this_thread(||OwnedJsonSchemaValidator::compile(&schema).unwrap());let held=heap.requested_bytes-heap.released_bytes;for value in law["valid"].as_array().unwrap(){assert!(validator.validate_json(&value.to_string()).is_ok())}for value in law["invalid"].as_array().unwrap(){assert!(validator.validate_json(&value.to_string()).is_err())}
 let (mut owner,heap)=observe_heap_allocations_on_this_thread(||ControlledRetirement::new(validator).unwrap_or_else(|_|panic!("original compiled schema ownership")));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:8192,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:128};let pointer=owner.original().unwrap()as *const _;for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_capacity_bytes:0,..grant},RetainedCloneGrant{maximum_depth:0,..grant}]{let (step,heap)=turn(&mut owner,denied);assert!(step.as_ref().map_or(true,|step|step.progress()==Default::default()));assert_eq!(heap,(0,0));assert_eq!(owner.original().unwrap()as *const _,pointer)}let mut turns=0;let mut births=0;let mut releases=0;for _ in 0..10000{if owner.terminal_is_empty(){break}let (step,heap)=turn(&mut owner,grant);let step=step.unwrap();assert!(step.progress().fits(grant));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));births+=heap.0;releases+=heap.1;turns+=1}assert!(owner.terminal_is_empty());assert_eq!(releases,held+births);let (_,heap)=observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
}

#[test]
fn intrinsic_values_preserve_the_independent_validation_corpus() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let documents: Vec<DslValue> = case["input"]["documents"].as_array().map_or_else(Vec::new, |documents| documents.iter().map(DslValue::from).collect());
        let validator = OwnedJsonSchemaValidator::compile_intrinsic_with_documents(&DslValue::from(&case["input"]["schema"]), &documents).unwrap();
        assert_eq!(validator.validate_intrinsic(&DslValue::from(&case["value"])).is_ok(), case["valid"].as_bool().unwrap(), "{}", case["id"]);
    }
}

#[test]
fn intrinsic_validation_controls_admission_before_copying_values() {
    let schema = DslValue::from(serde_json::json!({"type":"object","properties":{"n":{"type":"integer"}}}));
    let (validator, progress) = OwnedJsonSchemaValidator::compile_intrinsic_with_documents_and_control(&schema, &[], &ValidationControl::default()).unwrap();
    assert!(progress.visited_nodes > 0);
    let value = DslValue::from(serde_json::json!({"n":2}));
    assert!(validator.validate_intrinsic_with_control(&value, &ValidationControl::default()).unwrap().visited_nodes > 0);
    assert_eq!(validator.validate_intrinsic_with_control(&value, &ValidationControl::new(1)), Err(SchemaError::LimitExceeded(1)));
    let cancelled = ValidationControl::default(); cancelled.cancel();
    assert_eq!(validator.validate_intrinsic_with_control(&value, &cancelled), Err(SchemaError::Cancelled));
    assert!(matches!(OwnedJsonSchemaValidator::compile_intrinsic_with_documents_and_control(&schema, &[], &cancelled), Err(SchemaError::Cancelled)));
    let finite = OwnedJsonSchemaValidator::compile_intrinsic_with_documents(&DslValue::from(serde_json::json!({"type":"number"})), &[]).unwrap();
    assert!(finite.validate_intrinsic(&DslValue::float(f64::NAN)).is_err());
    assert!(finite.validate_intrinsic(&DslValue::float(f64::INFINITY)).is_err());
}

#[test]
fn unchanged_subset_corpus_matches_the_independent_oracle() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let documents: Vec<String> = case["input"]["documents"].as_array().map_or_else(Vec::new, |documents| documents.iter().map(serde_json::Value::to_string).collect());
        let validator = OwnedJsonSchemaValidator::compile_with_documents(&case["input"]["schema"].to_string(), &documents.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
        let source = case["value"].to_string();
        let validated = validator.validate_document_with_control(&source, &ValidationControl::default());
        assert_eq!(validated.is_ok(), case["valid"].as_bool().unwrap(), "{}", case["id"]);
        if let Ok((document, progress)) = validated {
            assert_eq!(serde_json::from_str::<serde_json::Value>(&document.to_string()).unwrap(), case["value"]);
            assert_eq!(validator.validate_json(&source).unwrap(), progress);
        }
    }
    for case in corpus["comparisons"].as_array().unwrap() {
        let schema = serde_json::json!({"const": case["left"]});
        let validator = OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap();
        assert_eq!(validator.is_valid_json(&case["right"].to_string()), case["equal"].as_bool().unwrap(), "{}", case["id"]);
    }
}

#[test]
fn validator_control_reports_progress_and_preserves_cancellation() {
    let validator = OwnedJsonSchemaValidator::compile(r#"{"type":"object","properties":{"n":{"type":"integer"}}}"#).unwrap();
    assert_eq!(validator.validate_json(r#"{"n":2}"#).unwrap().visited_nodes, 2);
    assert_eq!(validator.validate_json_with_control(r#"{"n":2}"#, &ValidationControl::new(1)), Err(SchemaError::LimitExceeded(1)));
    let cancelled = ValidationControl::default();
    cancelled.cancel();
    assert_eq!(validator.validate_json_with_control(r#"{"n":2}"#, &cancelled), Err(SchemaError::Cancelled));
}

#[test]
fn malformed_branch_schemas_refuse_before_instance_matching() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in corpus["compilationRefusals"].as_array().unwrap() {
        assert!(OwnedJsonSchemaValidator::compile(&case["input"]["schema"].to_string()).is_err(), "{}", case["id"]);
    }
}

#[test]
fn long_quantified_atoms_backtrack_without_growing_the_stack() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🏎️patterns/🧫️fixtures/repetition.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let pattern = row["pattern"].as_str().unwrap();
        let value = row["atom"].as_str().unwrap().repeat(row["count"].as_u64().unwrap() as usize) + row["suffix"].as_str().unwrap();
        let matcher = crate::PatternMatcher::compile(pattern).unwrap();
        assert_eq!(matcher.is_match(&value), row["expected"].as_bool().unwrap(), "{pattern}");
        if let Some(limit) = row["cancelAfterPolls"].as_u64() {
            let polls = std::cell::Cell::new(0);
            let stop = || { polls.set(polls.get() + 1); polls.get() >= limit };
            assert_eq!(matcher.is_match_with_cancellation(&value, &stop), None, "{pattern}");
            let schema = serde_json::json!({"type": "string", "pattern": pattern});
            let validator = OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap();
            let document = serde_json::to_string(&value).unwrap();
            polls.set(0);
            let result = validator.validate_document_observing(&document, &ValidationControl::default(), &stop);
            assert!(matches!(result, Err(SchemaError::Cancelled)));
            assert_eq!(polls.get(), limit);
            assert_eq!(matcher.is_match_with_cancellation(&value, &|| false), row["expected"].as_bool());
        }
    }
}

#[test]
fn cancellation_during_input_decoding_precedes_a_later_syntax_error() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/cancel-decoding.json")).unwrap();
    let schema = OwnedJsonSchemaValidator::compile(&case["schema"].to_string()).unwrap();
    let input = format!("{}{}{}", case["prefix"].as_str().unwrap(), case["item"].as_str().unwrap().repeat(case["count"].as_u64().unwrap() as usize), case["suffix"].as_str().unwrap());
    assert!(serde_json::from_str::<serde_json::Value>(&input).is_err());
    let calls = std::cell::Cell::new(0);
    let cancel = || { calls.set(calls.get() + 1); calls.get() >= case["cancelAt"].as_u64().unwrap() };
    let result = schema.validate_document_observing(&input, &ValidationControl::default(), &cancel);
    assert!(matches!(result, Err(SchemaError::Cancelled)), "{result:?}");
}
