//! 📇️ The guest half of the state-part contract: every part a gateway asks for has an arm in the guest's `read_state`.

const LAW: &str = include_str!("../../../🧫️fixtures/📇️state-parts/🔣️.json");
const GUEST: &str = include_str!("../../../🔌️plugin-app-impl/🦀️.rs");

fn listed() -> Vec<&'static str> {
    LAW.split("\"parts\": [").nth(1).expect("the law lists parts").split(']').next().expect("the list closes").split('"').skip(1).step_by(2).collect()
}

/// 📇️ A part asked for and not answered is `unknown state part` to the gateway: every save, view or history read that needs it fails.
#[test]
fn every_state_part_a_gateway_asks_is_answered() {
    let body = GUEST.split("async fn read_state(").nth(1).expect("the guest reads state").split("let answer = match part {").nth(1).expect("the guest matches the part").split("unknown state part").next().expect("the match closes");
    let answered = body.lines().filter(|line| line.starts_with("            \"")).flat_map(|line| line.split("=>").next().unwrap_or_default().split(" if ").next().unwrap_or_default().split('"').skip(1).step_by(2)).collect::<std::collections::BTreeSet<_>>();
    let missing = listed().into_iter().filter(|part| !answered.contains(part)).collect::<Vec<_>>();
    assert!(missing.is_empty(), "asked for and not answered: {missing:?}; answered: {answered:?}");
}
