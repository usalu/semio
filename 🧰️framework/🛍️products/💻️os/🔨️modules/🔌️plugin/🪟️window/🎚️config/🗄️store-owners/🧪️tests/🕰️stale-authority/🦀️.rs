use super::*;
#[test]
fn a_superseded_window_root_is_a_cancellation_never_an_invalid_value(){
    let refusal=stale_window_authority();
    assert_eq!(refusal.kind,ValueRefusalKind::Canceled);
    assert_eq!(refusal.to_string(),"original window authority is stale");
}
