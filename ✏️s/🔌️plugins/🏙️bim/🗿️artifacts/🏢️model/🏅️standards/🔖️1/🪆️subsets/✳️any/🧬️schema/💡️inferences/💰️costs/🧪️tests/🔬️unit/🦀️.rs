use super::*;
use std::collections::BTreeMap;

const BASES: [(&str, CostBasis); 10] = [
    ("Count", CostBasis::Count),
    ("Length", CostBasis::Length),
    ("GrossArea", CostBasis::GrossArea),
    ("NetArea", CostBasis::NetArea),
    ("SurfaceArea", CostBasis::SurfaceArea),
    ("GrossSideArea", CostBasis::GrossSideArea),
    ("NetSideArea", CostBasis::NetSideArea),
    ("GrossVolume", CostBasis::GrossVolume),
    ("NetVolume", CostBasis::NetVolume),
    ("Mass", CostBasis::Mass),
];

fn item(currency: &str, basis: CostBasis, unit_cost: f64, precision: f64) -> CostItem {
    CostItem { name: "Item".into(), currency: currency.into(), basis: Some(basis), unit_cost, precision }
}

fn link(type_id: &str, item: &str, factor: f64) -> TypeCostLink {
    TypeCostLink { type_id: type_id.into(), item: item.into(), factor }
}

fn element(storey: &str, type_id: &str, measures: &[(CostBasis, f64)]) -> CostQuantity {
    CostQuantity { storey: storey.into(), type_id: type_id.into(), measures: measures.iter().copied().collect() }
}

fn priced(quantity: f64, unit_cost: f64, factor: f64, precision: f64) -> ModelCosts {
    let items = BTreeMap::from([("i".to_string(), item("EUR", CostBasis::NetVolume, unit_cost, precision))]);
    let links = BTreeMap::from([("l".to_string(), link("t", "i", factor))]);
    let elements = BTreeMap::from([("e".to_string(), element("s", "t", &[(CostBasis::NetVolume, quantity)]))]);
    infer_costs(&items, &links, &elements)
}

fn scope(rows: &[(&str, &[(&str, f64)])]) -> BTreeMap<String, BTreeMap<String, f64>> {
    rows.iter().map(|(key, currencies)| (key.to_string(), currencies.iter().map(|(currency, value)| (currency.to_string(), *value)).collect())).collect()
}

fn codes(costs: &ModelCosts) -> Vec<(&'static str, String)> {
    costs.diagnostics.iter().map(|row| (row.code, row.link.clone())).collect()
}

#[test]
fn every_basis_is_named_by_its_schema_string_and_nothing_else() {
    for (name, basis) in BASES {
        assert_eq!(CostBasis::parse(name), Some(basis), "{name}");
    }
    for name in ["count", "net_volume", "NetVolume ", "", "Weight"] {
        assert_eq!(CostBasis::parse(name), None, "{name:?}");
    }
}

#[test]
fn the_product_is_exact_and_rounded_half_up_once() {
    let table = [
        ((1.0, 0.125, 1.0, 2.0), 0.13),
        ((1.0, 2.675, 1.0, 2.0), 2.68),
        ((3.0, 1.005, 1.0, 2.0), 3.02),
        ((0.5, 1.0, 1.0, 0.0), 1.0),
        ((1.0, 9.995, 1.0, 2.0), 10.0),
        ((8.0, 12.5, 1.1, 2.0), 110.0),
        ((0.333, 3.0, 1.0, 2.0), 1.0),
        ((1.0, 5e-10, 1.0, 9.0), 1e-9),
        ((2.5, 1.0, 1.0, 0.0), 3.0),
        ((1234.5678, 0.0123, 1.07, 4.0), 16.2481),
        ((1e6, 1e-6, 1.0, 3.0), 1.0),
        ((7.0, 0.1, 3.0, 1.0), 2.1),
    ];
    for ((quantity, unit_cost, factor, precision), expected) in table {
        let costs = priced(quantity, unit_cost, factor, precision);
        assert_eq!(costs.project, BTreeMap::from([("EUR".to_string(), expected)]), "{quantity} * {unit_cost} * {factor} to {precision} places");
        assert_eq!(costs.diagnostics, Vec::new(), "{quantity} * {unit_cost} * {factor}");
        assert_eq!(costs.lines.len(), 1);
        assert_eq!((costs.lines[0].quantity, costs.lines[0].unit_cost, costs.lines[0].factor, costs.lines[0].precision, costs.lines[0].total), (quantity, unit_cost, factor, precision, expected));
    }
}

#[test]
fn amounts_sum_exactly_per_element_type_storey_item_and_currency_without_conversion() {
    let items = BTreeMap::from([
        ("finish".to_string(), item("EUR", CostBasis::NetSideArea, 12.5, 2.0)),
        ("structure".to_string(), item("EUR", CostBasis::NetVolume, 100.0, 2.0)),
        ("import".to_string(), item("CHF", CostBasis::Count, 40.0, 2.0)),
    ]);
    let links = BTreeMap::from([("wall-finish".to_string(), link("wall-type", "finish", 1.1)), ("wall-structure".to_string(), link("wall-type", "structure", 1.0)), ("component-import".to_string(), link("component-type", "import", 1.0))]);
    let elements = BTreeMap::from([
        ("wall-a".to_string(), element("ground", "wall-type", &[(CostBasis::NetSideArea, 8.0), (CostBasis::NetVolume, 2.0)])),
        ("wall-b".to_string(), element("upper", "wall-type", &[(CostBasis::NetSideArea, 4.0), (CostBasis::NetVolume, 1.0)])),
        ("component".to_string(), element("ground", "component-type", &[(CostBasis::Count, 2.0)])),
    ]);
    let costs = infer_costs(&items, &links, &elements);
    assert_eq!(costs.project, BTreeMap::from([("CHF".to_string(), 80.0), ("EUR".to_string(), 465.0)]));
    assert_eq!(costs.storeys, scope(&[("ground", &[("CHF", 80.0), ("EUR", 310.0)]), ("upper", &[("EUR", 155.0)])]));
    assert_eq!(costs.types, scope(&[("component-type", &[("CHF", 80.0)]), ("wall-type", &[("EUR", 465.0)])]));
    assert_eq!(costs.items, scope(&[("finish", &[("EUR", 165.0)]), ("import", &[("CHF", 80.0)]), ("structure", &[("EUR", 300.0)])]));
    assert_eq!(costs.elements, scope(&[("component", &[("CHF", 80.0)]), ("wall-a", &[("EUR", 310.0)]), ("wall-b", &[("EUR", 155.0)])]));
    assert_eq!(costs.lines.len(), 5);
    assert_eq!(costs.diagnostics, Vec::new());
    assert_eq!(infer_costs(&items, &links, &elements), costs, "the same inputs cost the same");
}

#[test]
fn doubling_a_quantity_doubles_its_costs_and_restoring_it_restores_every_amount() {
    let items = BTreeMap::from([("finish".to_string(), item("EUR", CostBasis::NetSideArea, 12.5, 2.0))]);
    let links = BTreeMap::from([("l".to_string(), link("wall-type", "finish", 1.1))]);
    let mut elements = BTreeMap::from([("wall-a".to_string(), element("ground", "wall-type", &[(CostBasis::NetSideArea, 8.0)]))]);
    let original = infer_costs(&items, &links, &elements);
    elements.get_mut("wall-a").expect("the wall").measures.insert(CostBasis::NetSideArea, 16.0);
    assert_eq!(infer_costs(&items, &links, &elements).elements["wall-a"], BTreeMap::from([("EUR".to_string(), 220.0)]));
    elements.get_mut("wall-a").expect("the wall").measures.insert(CostBasis::NetSideArea, 8.0);
    assert_eq!(infer_costs(&items, &links, &elements), original);
}

#[test]
fn the_precision_is_a_whole_number_of_decimals_from_zero_to_nine() {
    for precision in [0.0, 1.0, 9.0] {
        assert_eq!(priced(1.0, 1.0, 1.0, precision).diagnostics, Vec::new(), "{precision}");
    }
    for precision in [-1.0, 10.0, 1.5, f64::NAN, f64::INFINITY] {
        let costs = priced(1.0, 1.0, 1.0, precision);
        assert_eq!(codes(&costs), vec![("cost.item-invalid", "l".to_string())], "{precision}");
        assert!(costs.project.is_empty() && costs.lines.is_empty(), "{precision}: no amount is published");
    }
}

#[test]
fn a_missing_or_invalid_item_or_link_is_a_diagnostic_and_publishes_no_amount() {
    let blank = CostItem { name: "Blank".into(), ..item("  ", CostBasis::NetVolume, 1.0, 2.0) };
    let unnamed = CostItem { name: " ".into(), ..item("EUR", CostBasis::NetVolume, 1.0, 2.0) };
    let items = BTreeMap::from([
        ("blank".to_string(), blank),
        ("cheap".to_string(), item("EUR", CostBasis::NetVolume, -1.0, 2.0)),
        ("good".to_string(), item("EUR", CostBasis::NetVolume, 100.0, 2.0)),
        ("nobasis".to_string(), CostItem { basis: None, ..item("EUR", CostBasis::NetVolume, 1.0, 2.0) }),
        ("nonfinite".to_string(), item("EUR", CostBasis::NetVolume, f64::NAN, 2.0)),
        ("unnamed".to_string(), unnamed),
    ]);
    let links = BTreeMap::from([
        ("a-missing".to_string(), link("wall-type", "absent", 1.0)),
        ("b-cheap".to_string(), link("wall-type", "cheap", 1.0)),
        ("c-blank".to_string(), link("wall-type", "blank", 1.0)),
        ("d-nobasis".to_string(), link("wall-type", "nobasis", 1.0)),
        ("e-nonfinite".to_string(), link("wall-type", "nonfinite", 1.0)),
        ("f-unnamed".to_string(), link("wall-type", "unnamed", 1.0)),
        ("g-negative-factor".to_string(), link("wall-type", "good", -1.0)),
        ("h-blank-type".to_string(), link(" ", "good", 1.0)),
        ("i-nan-factor".to_string(), link("wall-type", "good", f64::NAN)),
        ("z-good".to_string(), link("wall-type", "good", 1.0)),
    ]);
    let elements = BTreeMap::from([("wall".to_string(), element("ground", "wall-type", &[(CostBasis::NetVolume, 2.0)]))]);
    let costs = infer_costs(&items, &links, &elements);
    let expected: Vec<(&str, &str)> = vec![
        ("cost.item-missing", "a-missing"),
        ("cost.item-invalid", "b-cheap"),
        ("cost.item-invalid", "c-blank"),
        ("cost.item-invalid", "d-nobasis"),
        ("cost.item-invalid", "e-nonfinite"),
        ("cost.item-invalid", "f-unnamed"),
        ("cost.link-invalid", "g-negative-factor"),
        ("cost.link-invalid", "h-blank-type"),
        ("cost.link-invalid", "i-nan-factor"),
    ];
    assert_eq!(codes(&costs).iter().map(|(code, link)| (*code, link.as_str())).collect::<Vec<_>>(), expected);
    assert_eq!(costs.diagnostics[0], CostDiagnostic { code: "cost.item-missing", link: "a-missing".into(), item: "absent".into(), element: String::new() }, "a link diagnostic names no element");
    assert_eq!(costs.project, BTreeMap::from([("EUR".to_string(), 200.0)]), "only the valid link prices the wall");
    assert_eq!(costs.lines.len(), 1);
}

#[test]
fn an_invalid_quantity_is_diagnosed_per_element_and_the_other_elements_stay_priced() {
    let items = BTreeMap::from([("i".to_string(), item("EUR", CostBasis::NetVolume, 10.0, 2.0))]);
    let links = BTreeMap::from([("l".to_string(), link("t", "i", 1.0))]);
    let elements = BTreeMap::from([
        ("a-negative".to_string(), element("s", "t", &[(CostBasis::NetVolume, -1.0)])),
        ("b-nan".to_string(), element("s", "t", &[(CostBasis::NetVolume, f64::NAN)])),
        ("c-infinite".to_string(), element("s", "t", &[(CostBasis::NetVolume, f64::INFINITY)])),
        ("d-fine".to_string(), element("s", "t", &[(CostBasis::NetVolume, 1.5)])),
    ]);
    let costs = infer_costs(&items, &links, &elements);
    assert_eq!(costs.diagnostics.iter().map(|row| (row.code, row.element.as_str())).collect::<Vec<_>>(), vec![("cost.quantity-invalid", "a-negative"), ("cost.quantity-invalid", "b-nan"), ("cost.quantity-invalid", "c-infinite")]);
    assert_eq!(costs.project, BTreeMap::from([("EUR".to_string(), 15.0)]));
    assert!(!costs.elements.contains_key("a-negative"), "an invalid quantity publishes no amount");
}

#[test]
fn an_amount_no_double_holds_is_an_overflow_diagnostic_and_publishes_nothing() {
    let costs = priced(1.0, 1e300, 1e300, 2.0);
    assert_eq!(costs.diagnostics, vec![CostDiagnostic { code: "cost.overflow", link: "l".into(), item: "i".into(), element: "e".into() }]);
    assert!(costs.lines.is_empty() && costs.project.is_empty() && costs.elements.is_empty());
}

#[test]
fn elements_of_unlinked_types_cost_nothing_and_a_missing_measure_counts_as_zero() {
    let items = BTreeMap::from([("i".to_string(), item("EUR", CostBasis::Mass, 3.0, 2.0))]);
    let links = BTreeMap::from([("l".to_string(), link("linked", "i", 1.0))]);
    let elements = BTreeMap::from([("bare".to_string(), element("s", "linked", &[])), ("other".to_string(), element("s", "unlinked", &[(CostBasis::Mass, 9.0)]))]);
    let costs = infer_costs(&items, &links, &elements);
    assert_eq!(costs.diagnostics, Vec::new());
    assert_eq!(costs.lines.iter().map(|line| (line.element.as_str(), line.quantity, line.total)).collect::<Vec<_>>(), vec![("bare", 0.0, 0.0)]);
    assert_eq!(costs.project, BTreeMap::from([("EUR".to_string(), 0.0)]));
    assert!(!costs.elements.contains_key("other"));
}

#[test]
fn nothing_authored_costs_nothing() {
    assert_eq!(infer_costs(&BTreeMap::new(), &BTreeMap::new(), &BTreeMap::new()), ModelCosts::default());
}
