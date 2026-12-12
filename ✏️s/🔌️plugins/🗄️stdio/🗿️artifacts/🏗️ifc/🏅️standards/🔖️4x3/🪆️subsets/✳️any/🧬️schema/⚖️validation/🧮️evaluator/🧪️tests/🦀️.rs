//! 🧪️ Native EXPRESS evaluator laws share the language-neutral corpus through the published evaluator surface.
#![cfg(test)]
use semio_s_artifact_stdio_ifc4x3_evaluator::*;
use semio_s_artifact_stdio_ifc4x3_schema as catalog;
use semio_s_artifact_stdio_ifc4x3_step as io;
use ast::{ExpressAggregateEntry, ExpressCase, ExpressExpression, ExpressExpressionKind, ExpressFunction, ExpressGlobalRule, ExpressInverse, ExpressProgram, ExpressRule, ExpressStatement, ExpressStatementKind, ExpressVariable};
#[path = "../../execution-tests.rs"]
mod execution_tests;
mod tests {
    use super::*;
    #[test]
    fn complete_native_program_matches_language_neutral_corpus_counts() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../native-cases.json")).unwrap();
        let program = ifc4x3_express_program();
        assert_eq!(program.schema, fixture["schema"].as_str().unwrap());
        for (name, actual) in [
            ("rules", program.rules.len()),
            ("derived", program.derived.len()),
            ("functions", program.functions.len()),
            ("globalRules", program.global_rules.len()),
            ("inverse", program.inverse.len()),
            ("bounds", program.bounds.len()),
            ("unique", program.unique.len()),
        ] {
            assert_eq!(actual, fixture["compiled"][name].as_u64().unwrap() as usize, "{name}");
        }
        for name in fixture["globalRules"].as_array().unwrap() {
            assert!(program.global_rules.iter().any(|rule| rule.name == name.as_str().unwrap()));
        }
        assert_eq!(IFC4X3_NATIVE_EXPRESS_EXECUTION, fixture["nativeSemanticExecution"].as_bool().unwrap());
    }
}
