//! 📇️ The gateway half of the state-part contract: the gateway asks a guest for exactly the parts the law lists, which the
//! guest's law answers.

const LAW: &str = include_str!("../../../../../🔌️plugin/🧵️instance/🧫️fixtures/📇️state-parts/🔣️.json");
const SOURCES: [&str; 5] = [
    include_str!("../../🦀️.rs"),
    include_str!("../../../🔀️routing-and-shell-routed/🦀️.rs"),
    include_str!("../../../🕰️artifact-history/🦀️.rs"),
    include_str!("../../../../🎥️view/🦀️.rs"),
    include_str!("../../../🛂️gateway-backend/🔌️plugin-activation-and-bindings/🦀️.rs"),
];
const FACETS: &str = r#"("config" | "draft" | "windowConfigs" | "children", Subject::Guest) => decoded()?"#;

/// 📇️ A part the gateway asks for is listed, and a listed part is asked for.
#[test]
fn the_gateway_asks_for_exactly_the_listed_state_parts() {
    let listed = LAW.split("\"parts\": [").nth(1).expect("the law lists parts").split(']').next().expect("the list closes").split('"').skip(1).step_by(2).collect::<std::collections::BTreeSet<_>>();
    let mut asked = ["\"part\": \"", "\"part\", \"", "part(\""].iter().flat_map(|opening| SOURCES.iter().flat_map(move |source| source.split(opening).skip(1))).filter_map(|rest| rest.split('"').next()).collect::<std::collections::BTreeSet<_>>();
    assert!(SOURCES[2].contains(FACETS), "the history facets read by part moved: name them here");
    asked.extend(FACETS.split(", Subject").next().unwrap_or_default().split('"').skip(1).step_by(2));
    assert_eq!(asked, listed);
}
