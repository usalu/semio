use super::*;

fn both(text: LocalizedCopy) -> (String, String) {
    (text.en, text.de)
}

fn pair(en: &str, de: &str) -> (String, String) {
    (en.to_owned(), de.to_owned())
}

#[test]
fn a_known_code_reads_by_its_name_and_an_unknown_one_is_quoted() {
    assert_eq!(both(fuel_type_name("gas")), pair("Natural gas", "Erdgas"));
    assert_eq!(both(connection_medium_name("water")), pair("Water", "Wasser"));
    assert_eq!(both(connection_type_name("weld")), pair("Welded", "Schweißanschluss"));
    assert_eq!(both(pressure_class_name("PN16")), pair("PN 16", "PN 16"));
    assert_eq!(both(language_name("de")), pair("German", "Deutsch"));
    assert_eq!(both(attribute_value_name("TYPE_CODE", "TYPE-A")), pair("Type A", "Typ A"));
    assert_eq!(both(fuel_type_name("wood")), pair("`wood`", "`wood`"));
    assert_eq!(both(fuel_type_name("")), pair("(empty)", "(leer)"));
}

#[test]
fn an_attribute_is_told_by_its_name_its_unit_and_where_needed_its_key() {
    assert_eq!(both(attribute_name("airflow_m3_s")), pair("Air flow (m³/s, key `airflow_m3_s`)", "Luftvolumenstrom (m³/s, Schlüssel `airflow_m3_s`)"));
    assert_eq!(both(attribute_name("fuel_type")), pair("Fuel type (key `fuel_type`)", "Energieträger (Schlüssel `fuel_type`)"));
    assert_eq!(both(attribute_name("kvs")), pair("Flow coefficient kvs (m³/h, key `kvs`)", "Durchflusskoeffizient kvs (m³/h, Schlüssel `kvs`)"));
    assert_eq!(both(attribute_label("nominal_flow_m3_s")), pair("Nominal flow (m³/s)", "Nennvolumenstrom (m³/s)"));
    assert_eq!(both(attribute_label("colour")), pair("Attribute `colour`", "Attribut `colour`"));
    assert_eq!(both(attribute_field_name("kvsM3S")), pair("Flow coefficient kvs (m³/s)", "Durchflusskoeffizient kvs (m³/s)"));
    assert_eq!(both(attribute_field_name("pressureClass")), pair("Pressure class", "Druckstufe"));
    assert_eq!(both(attribute_name("colour")), pair("Attribute `colour`", "Attribut `colour`"));
    assert_eq!(both(attribute_name("")), pair("Attribute (empty)", "Attribut (leer)"));
}

#[test]
fn a_field_path_reads_as_words() {
    for (path, en, de) in [
        ("catalog.file.recordCount", "Record count", "Satzanzahl"),
        ("catalog.products[0].configuration.attributes.kvsM3S", "product 1, Flow coefficient kvs", "Produkt 1, Durchflusskoeffizient kvs"),
        ("catalog.products[1].configuration.functionRefs[2]", "product 2, curve reference 3", "Produkt 2, Kennlinienreferenz 3"),
        ("catalog.products[0].records[4].family", "product 1, record 5, Record family", "Produkt 1, Satz 5, Satzart"),
        ("geometry[id=a.b].bbox.maxX", "geometry `a.b`, Largest x", "Geometrie `a.b`, Größtes x"),
        ("geometry[id=g].parameters.scale", "geometry `g`, parameter `scale`", "Geometrie `g`, Parameter `scale`"),
        ("geometry[id=g].connections[0].position[2]", "geometry `g`, connection 1, Position z", "Geometrie `g`, Anschluss 1, Lage z"),
        ("curves[id=k].xUnit.siFactor", "characteristic curve `k`, SI factor of the x unit", "Kennlinie `k`, SI-Faktor der x-Einheit"),
        ("curves[id=k].points[3].y", "characteristic curve `k`, point 4, y", "Kennlinie `k`, Punkt 4, y"),
    ] {
        assert_eq!(both(field_name(path)), pair(en, de), "{path}");
    }
}
