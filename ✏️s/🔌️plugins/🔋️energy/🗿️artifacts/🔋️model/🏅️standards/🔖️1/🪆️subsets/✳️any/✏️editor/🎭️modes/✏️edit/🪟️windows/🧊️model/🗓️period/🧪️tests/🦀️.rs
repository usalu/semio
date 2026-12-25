//! 🧪️ The month selector is named in both languages, reachable by keyboard and clamps to the closed months.
use super::*;

fn text_of(node: &BuiltNode) -> String {
    let semio_plugin::Component::Text(props) = &node.component else { panic!("a text node") };
    props.value.to_string()
}

#[test]
fn the_selector_names_the_period_and_the_slider_in_english_and_german() {
    for (locale, title, last) in [(Locale::En, "Result period", "February"), (Locale::De, "Ergebniszeitraum", "Februar")] {
        let node = period_control(&[(2007, 1), (2007, 2)], 99, locale).unwrap();
        let children: Vec<&BuiltNode> = node.children.iter().collect();
        assert_eq!(children.len(), 2);
        assert_eq!(text_of(children[0]), format!("{title}: {last}"));
        assert_eq!(children[1].key.as_str(), PERIOD_SLIDER_NODE_ID);
        assert_eq!(children[1].accessibility.label, Some(ui_label(title).unwrap()));
    }
}
