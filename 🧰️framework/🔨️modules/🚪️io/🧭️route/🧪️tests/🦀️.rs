//! 🧪️ Runs the language-agnostic route fixture against [`best_io_route`].

use super::{best_io_route, IO_ROUTE_MAX_HOPS};
use crate::vocabulary::{IoEntryDescriptor, IoFidelity};
use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
use semio_framework_artifact_reference::ArtifactDialect;

fn dialect(coordinate: &serde_json::Value) -> ArtifactDialect {
    ArtifactDialect::parse_coordinate(coordinate.as_str().expect("coordinate")).expect("dialect coordinate")
}

fn fidelity(name: &serde_json::Value) -> IoFidelity {
    match name.as_str().expect("fidelity") {
        "Exact" => IoFidelity::Exact,
        "Canonical" => IoFidelity::Canonical,
        "Semantic" => IoFidelity::Semantic,
        "Lossy" => IoFidelity::Lossy,
        other => panic!("unknown fidelity {other}"),
    }
}

#[test]
fn shared_route_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("route fixture");
    assert_eq!(fixture["maxHops"].as_u64(), Some(u64::from(IO_ROUTE_MAX_HOPS)));
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let entries: Vec<IoEntryDescriptor> = case["edges"].as_array().expect("edges").iter().map(|edge| IoEntryDescriptor { from: dialect(&edge[0]), into: dialect(&edge[1]), fidelity: fidelity(&edge[2]), sniffs: false }).collect();
        for query in case["queries"].as_array().expect("queries") {
            let (from, into) = (dialect(&query["from"]), dialect(&query["into"]));
            let max_hops = query["maxHops"].as_u64().map_or(IO_ROUTE_MAX_HOPS, |hops| u8::try_from(hops).expect("hops"));
            for reversed in [false, true] {
                let mut ordered = entries.clone();
                if reversed {
                    ordered.reverse();
                }
                let route = best_io_route(ordered, &from, &into, max_hops);
                let actual = route.as_ref().map(|route| (route.hops.iter().map(|hop| hop.into.to_coordinate()).collect::<Vec<_>>(), route.fidelity));
                let expected = query["route"].as_array().map(|hops| (hops.iter().map(|hop| hop.as_str().expect("hop").to_string()).collect::<Vec<_>>(), fidelity(&query["fidelity"])));
                assert_eq!(actual, expected, "{name}: {} -> {} within {max_hops}", from.to_coordinate(), into.to_coordinate());
            }
        }
    }
}
