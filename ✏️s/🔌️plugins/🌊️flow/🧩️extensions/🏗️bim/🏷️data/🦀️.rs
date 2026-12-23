//! 🏷️ Element data: property sets, classification and the layer build-up of walls, slabs and roofs.

use super::model::{Data, OPENINGS};
use super::operator::{boolean, number, text, Arguments, Definition, Outputs, Type, ANY, SCALARS};
use Type::{Element, List, Number, Scalar, Text};

const LAYERED: &[&str] = &["wall", "slab", "roof"];
const FUNCTIONS: [&str; 6] = ["Structure", "Substrate", "Insulation", "Finish", "Membrane", "Core"];

fn key<'a>(args: &'a Arguments, name: &str) -> Result<&'a str, String> {
    let value = args.text(name)?;
    if value.is_empty() || value == "$schema" { Err(format!("{name} must not be empty")) } else { Ok(value) }
}

/// 📦️ Wraps a stored atom as a channel value.
pub fn wrap(value: &Data) -> Data {
    match value {
        Data::Boolean(value) => boolean(*value),
        Data::Text(value) => text(value.clone()),
        other => number(other.as_f64().unwrap_or(0.0)),
    }
}

/// 🔍️ Finds a property by set and name; an empty set name searches every set.
pub fn property<'a>(element: &'a Data, set: &str, name: &str) -> Option<&'a Data> {
    let sets = element.get("properties")?;
    if set.is_empty() { sets.entries().into_iter().find_map(|(_, values)| values.get(name)) } else { sets.get(set)?.get(name) }
}

fn map_entry(element: &Data, key: &str) -> Data {
    element.get(key).cloned().unwrap_or_else(|| Data::Map(Default::default()))
}

fn set_property(args: &Arguments) -> Outputs {
    let mut element = args.element("element", ANY)?.clone();
    let (set, name, value) = (key(args, "set")?, key(args, "name")?, args.scalar("value")?.clone());
    let mut sets = map_entry(&element, "properties");
    let mut values = map_entry(&sets, set);
    values.set(name, value);
    sets.set(set, values);
    element.set("properties", sets);
    Ok(vec![("updated", element)])
}

fn get_property(args: &Arguments) -> Outputs {
    let element = args.element("element", ANY)?;
    let (set, name) = (args.text("set")?, key(args, "name")?);
    let value = property(element, set, name).ok_or_else(|| format!("{} has no property {name}{}", element.kind(), if set.is_empty() { String::new() } else { format!(" in {set}") }))?;
    Ok(vec![("value", wrap(value))])
}

fn properties(args: &Arguments) -> Outputs {
    let element = args.element("element", ANY)?;
    let sets = element.get("properties").map(Data::entries).unwrap_or_default();
    let all: Vec<(String, &Data)> = sets.into_iter().flat_map(|(set, values)| values.entries().into_iter().map(move |(name, value)| (format!("{set}.{name}"), value))).collect();
    Ok(vec![("names", Data::list(all.iter().map(|(name, _)| text(name.clone())))), ("values", Data::list(all.iter().map(|(_, value)| wrap(value))))])
}

fn classify(args: &Arguments) -> Outputs {
    let mut element = args.element("element", ANY)?.clone();
    let (system, code) = (key(args, "system")?, key(args, "code")?);
    let mut classifications = map_entry(&element, "classifications");
    classifications.set(system, Data::text(code));
    element.set("classifications", classifications);
    Ok(vec![("updated", element)])
}

fn layer(args: &Arguments) -> Outputs {
    let material = args.element("material", &["material"])?.clone();
    let fields = [("material", material), ("thickness", Data::Number(args.positive("thickness")?)), ("function", Data::text(args.choice("function", &FUNCTIONS)?))];
    Ok(vec![("layer", Data::record("layer", fields))])
}

fn set_layers(args: &Arguments) -> Outputs {
    let mut element = args.element("element", LAYERED)?.clone();
    let layers: Vec<Data> = args.elements("layers", &["layer"])?.into_iter().cloned().collect();
    if layers.is_empty() {
        return Err("layers needs at least one layer".into());
    }
    let thickness: f64 = layers.iter().map(|layer| layer.number("thickness")).sum();
    element.set("thickness", Data::Number(thickness));
    element.set("layers", Data::list(layers));
    Ok(vec![("updated", element)])
}

fn layers(args: &Arguments) -> Outputs {
    let element = args.element("element", LAYERED)?;
    if OPENINGS.contains(&element.kind()) {
        return Err("openings have no layers".into());
    }
    let layers: Vec<Data> = element.list_at("layers").into_iter().cloned().collect();
    Ok(vec![("layers", Data::list(layers)), ("thickness", number(element.number("thickness")))])
}

pub static DEFINITIONS: &[Definition] = &[
    Definition { id: "bim.data.setProperty", name: "Set Property", abbreviation: "SetP", icon: "emoji:✏️", summary: "Writes one value into a property set of an element", group: "Data", inputs: &[("element", Element(ANY)), ("set", Text("Pset_Custom")), ("name", Text("Property")), ("value", Scalar(""))], outputs: &[("updated", ANY)], run: set_property },
    Definition { id: "bim.data.getProperty", name: "Get Property", abbreviation: "GetP", icon: "emoji:📖️", summary: "Reads one property; an empty set searches all sets", group: "Data", inputs: &[("element", Element(ANY)), ("set", Text("")), ("name", Text("Property"))], outputs: &[("value", SCALARS)], run: get_property },
    Definition { id: "bim.data.properties", name: "Properties", abbreviation: "Prop", icon: "emoji:📋️", summary: "Lists every property of an element as set.name", group: "Data", inputs: &[("element", Element(ANY))], outputs: &[("names", &["list"]), ("values", &["list"])], run: properties },
    Definition { id: "bim.data.classify", name: "Classify", abbreviation: "Clas", icon: "emoji:🏷️", summary: "Assigns a classification code of one system", group: "Data", inputs: &[("element", Element(ANY)), ("system", Text("Uniclass")), ("code", Text("EF_25_10"))], outputs: &[("updated", ANY)], run: classify },
    Definition { id: "bim.data.layer", name: "Layer", abbreviation: "Layr", icon: "emoji:🍰️", summary: "Defines a material layer with thickness and function", group: "Data", inputs: &[("material", Element(&["material"])), ("thickness", Number(0.1)), ("function", Text("Structure"))], outputs: &[("layer", &["layer"])], run: layer },
    Definition { id: "bim.data.setLayers", name: "Set Layers", abbreviation: "SetL", icon: "emoji:🥪️", summary: "Builds up a wall, slab or roof; thickness is the sum", group: "Data", inputs: &[("element", Element(LAYERED)), ("layers", List(&["layer"]))], outputs: &[("updated", LAYERED)], run: set_layers },
    Definition { id: "bim.data.layers", name: "Layers", abbreviation: "Lyrs", icon: "emoji:📚️", summary: "Reads the layers and total thickness of an element", group: "Data", inputs: &[("element", Element(LAYERED))], outputs: &[("layers", &["list"]), ("thickness", &["number"])], run: layers },
];
