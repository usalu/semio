use super::{analyse_symbols, SymbolFault, SymbolUse};
use semio_framework_test_fixtures::{fixture_path, fixture_text};
use serde_json::Value;

fn symbol(row: &Value) -> SymbolUse<'_> {
    SymbolUse { id: row["id"].as_str().unwrap_or_default(), nodes: row["nodes"].as_u64().unwrap() as usize, instances: row["instances"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect() }
}

fn symbols(value: &Value) -> Vec<SymbolUse<'_>> {
    value.as_array().unwrap().iter().map(symbol).collect()
}

fn name(fault: SymbolFault) -> &'static str {
    match fault {
        SymbolFault::Cycle => "cycle",
        SymbolFault::Missing => "missing",
        SymbolFault::Depth => "depth",
        SymbolFault::Nodes => "nodes",
    }
}

#[test]
fn symbol_graphs_match_shared_cases() {
    let fixture: Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/💠️symbols/🔣️.json")).unwrap();
    for row in fixture["analysis"].as_array().unwrap() {
        let definitions = symbols(&row["symbols"]);
        match analyse_symbols(&definitions, &symbol(&row["roots"])) {
            Ok(actual) => {
                let order: Vec<&str> = actual.order.iter().map(|index| definitions[*index].id).collect();
                assert_eq!(serde_json::json!({ "order": order, "depth": actual.depth, "expanded": actual.expanded }), row["expected"], "{}", row["name"]);
            }
            Err(fault) => assert_eq!(Some(name(fault)), row["expected"]["fault"].as_str(), "{}", row["name"]),
        }
    }
    for row in fixture["cycle"].as_array().unwrap() {
        assert_eq!(super::symbol_would_cycle(&symbols(&row["symbols"]), row["container"].as_str().unwrap(), row["target"].as_str().unwrap()), row["expected"].as_bool().unwrap());
    }
    for row in fixture["chain"].as_array().unwrap() {
        let length = row["length"].as_u64().unwrap() as usize;
        let ids: Vec<String> = (0..length).map(|index| format!("s{index}")).collect();
        let definitions: Vec<SymbolUse<'_>> = (0..length).map(|index| SymbolUse { id: &ids[index], nodes: 1, instances: ids.get(index + 1).map(String::as_str).into_iter().collect() }).collect();
        let roots = SymbolUse { id: "", nodes: 0, instances: vec![&ids[0]] };
        assert_eq!(analyse_symbols(&definitions, &roots).err().map(name), row["expected"].as_str());
    }
}
