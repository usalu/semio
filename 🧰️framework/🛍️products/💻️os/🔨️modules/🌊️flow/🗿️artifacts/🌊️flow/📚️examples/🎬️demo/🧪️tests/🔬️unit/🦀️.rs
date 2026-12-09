use super::*;

#[test]
fn the_demo_text_is_the_printed_flow_document() {
    assert!(FLOW_DEMO_TEXT.starts_with("semio flow.flow.dsl v1"));
}

#[test]
fn the_demo_wires_the_slider_through_the_adder_into_the_preview() {
    assert!(FLOW_DEMO_TEXT.contains("s1 slider@number->add@a") && FLOW_DEMO_TEXT.contains("s2 add@sum->preview"));
}
