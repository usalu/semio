//! 📐️ Quantity take-off: areas, volumes, lengths, ratios and material amounts; the rule of each is its summary.

use super::model::{gross_area, net_area, volume, walk, Data};
use super::operator::{number, text, Arguments, Definition, Outputs, Type, MODELS};
use std::collections::BTreeMap;
use Type::{Element, Text};

const BUILT: &[&str] = &["site", "building"];

fn nodes<'a>(args: &'a Arguments, key: &str, kinds: &[&str]) -> Result<Vec<&'a Data>, String> {
    Ok(walk(args.element(key, kinds)?)?.into_iter().map(|visit| visit.node).collect())
}

/// 🧾️ Gross and net floor area of one story.
struct Floor {
    slabs: bool,
    gross: f64,
    net: f64,
    spaces: f64,
}

fn floor(story: &Data) -> Result<Floor, String> {
    let parts: Vec<&Data> = walk(story)?.into_iter().map(|visit| visit.node).collect();
    let sum = |kind: &str, value: fn(&Data) -> f64| parts.iter().filter(|part| part.kind() == kind).map(|part| value(part)).sum::<f64>();
    let slabs = parts.iter().any(|part| part.kind() == "slab");
    let spaced = parts.iter().any(|part| part.kind() == "space");
    let spaces = sum("space", |part| part.number("area"));
    let solids = sum("wall", |part| part.number("length") * part.number("thickness")) + sum("column", |part| part.number("width") * part.number("depth"));
    let gross = if slabs { sum("slab", |part| part.number("width") * part.number("depth")) } else { spaces + solids };
    let net = if spaced { spaces } else { (gross - solids).max(0.0) };
    Ok(Floor { slabs, gross, net, spaces })
}

fn floors<'a>(args: &'a Arguments, key: &str, kinds: &[&str]) -> Result<Vec<(&'a Data, Floor)>, String> {
    nodes(args, key, kinds)?.into_iter().filter(|node| node.kind() == "story").map(|story| Ok((story, floor(story)?))).collect()
}

fn enclosed(story: &Floor) -> f64 {
    if story.slabs { story.gross } else { story.spaces }
}

fn floor_area(args: &Arguments) -> Outputs {
    let total: f64 = floors(args, "building", &["building"])?.iter().map(|(_, floor)| enclosed(floor)).sum();
    Ok(vec![("floorArea", number(total))])
}

fn gross_volume(args: &Arguments) -> Outputs {
    let total: f64 = floors(args, "building", &["building"])?.iter().map(|(story, floor)| enclosed(floor) * story.number("height")).sum();
    Ok(vec![("grossVolume", number(total))])
}

fn measured(args: &Arguments, measure: fn(&Data, bool) -> Option<f64>, what: &str) -> Outputs {
    let kind = args.text("type")?;
    let elements: Vec<&Data> = nodes(args, "model", MODELS)?.into_iter().filter(|node| node.kind() == kind).collect();
    let total = |net: bool| elements.iter().map(|element| measure(element, net).ok_or_else(|| format!("{kind} has no {what}"))).sum::<Result<f64, String>>();
    Ok(vec![("gross", number(total(false)?)), ("net", number(total(true)?)), ("count", number(elements.len() as f64))])
}

fn area(args: &Arguments) -> Outputs {
    measured(args, |element, net| if net { net_area(element) } else { gross_area(element) }, "face area")
}

fn solid(args: &Arguments) -> Outputs {
    measured(args, |element, net| volume(element, if net { net_area } else { gross_area }), "volume")
}

fn wall_length(args: &Arguments) -> Outputs {
    let walls: Vec<&Data> = nodes(args, "model", MODELS)?.into_iter().filter(|node| node.kind() == "wall").collect();
    Ok(vec![("length", number(walls.iter().map(|wall| wall.number("length")).sum())), ("count", number(walls.len() as f64))])
}

fn window_to_floor(args: &Arguments) -> Outputs {
    let windows: f64 = nodes(args, "model", &["site", "building", "story"])?.iter().filter(|node| node.kind() == "window").map(|window| window.number("width") * window.number("height")).sum();
    let floor: f64 = floors(args, "model", &["site", "building", "story"])?.iter().map(|(_, floor)| floor.gross).sum();
    if floor <= 0.0 {
        return Err("the model has no floor area".into());
    }
    Ok(vec![("ratio", number(windows / floor)), ("windowArea", number(windows)), ("floorArea", number(floor))])
}

fn materials(args: &Arguments) -> Outputs {
    let mut totals: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    let mut add = |material: &Data, amount: f64| {
        let total = totals.entry(material.string("name").to_string()).or_default();
        total.0 += amount;
        total.1 += amount * material.number("density");
    };
    for element in nodes(args, "model", MODELS)? {
        let layers = element.list_at("layers");
        if layers.is_empty() {
            if let (Some(material), Some(amount)) = (element.get("material"), volume(element, net_area)) {
                add(material, amount);
            }
        } else if let Some(face) = net_area(element) {
            for layer in layers {
                if let Some(material) = layer.get("material") {
                    add(material, face * layer.number("thickness"));
                }
            }
        }
    }
    Ok(vec![
        ("materials", Data::list(totals.keys().map(|name| text(name.clone())))),
        ("volumes", Data::list(totals.values().map(|total| number(total.0)))),
        ("masses", Data::list(totals.values().map(|total| number(total.1)))),
    ])
}

fn story_areas(args: &Arguments) -> Outputs {
    let floors = floors(args, "building", BUILT)?;
    Ok(vec![
        ("names", Data::list(floors.iter().map(|(story, _)| text(story.string("name"))))),
        ("gross", Data::list(floors.iter().map(|(_, floor)| number(floor.gross)))),
        ("net", Data::list(floors.iter().map(|(_, floor)| number(floor.net)))),
        ("grossTotal", number(floors.iter().map(|(_, floor)| floor.gross).sum())),
        ("netTotal", number(floors.iter().map(|(_, floor)| floor.net).sum())),
    ])
}

pub static DEFINITIONS: &[Definition] = &[
    Definition { id: "bim.measure.floorArea", name: "Floor Area", abbreviation: "FlAr", icon: "emoji:📐️", summary: "Slab area per story, or space areas without a slab, summed", group: "Measure", inputs: &[("building", Element(&["building"]))], outputs: &[("floorArea", &["number"])], run: floor_area },
    Definition { id: "bim.measure.grossVolume", name: "Gross Volume", abbreviation: "GVol", icon: "emoji:📦️", summary: "Floor area times story height, summed over stories", group: "Measure", inputs: &[("building", Element(&["building"]))], outputs: &[("grossVolume", &["number"])], run: gross_volume },
    Definition { id: "bim.measure.area", name: "Element Area", abbreviation: "ElAr", icon: "emoji:🟥️", summary: "Gross face area; net deducts the openings placed in it", group: "Measure", inputs: &[("model", Element(MODELS)), ("type", Text("wall"))], outputs: &[("gross", &["number"]), ("net", &["number"]), ("count", &["number"])], run: area },
    Definition { id: "bim.measure.volume", name: "Element Volume", abbreviation: "ElVo", icon: "emoji:🧊️", summary: "Gross solid volume; net deducts openings times thickness", group: "Measure", inputs: &[("model", Element(MODELS)), ("type", Text("wall"))], outputs: &[("gross", &["number"]), ("net", &["number"]), ("count", &["number"])], run: solid },
    Definition { id: "bim.measure.wallLength", name: "Wall Length", abbreviation: "WLen", icon: "emoji:📏️", summary: "Sum of the axis lengths of all walls", group: "Measure", inputs: &[("model", Element(MODELS))], outputs: &[("length", &["number"]), ("count", &["number"])], run: wall_length },
    Definition { id: "bim.measure.windowToFloor", name: "Window To Floor", abbreviation: "WFR", icon: "emoji:🌞️", summary: "Window area divided by gross floor area", group: "Measure", inputs: &[("model", Element(&["site", "building", "story"]))], outputs: &[("ratio", &["number"]), ("windowArea", &["number"]), ("floorArea", &["number"])], run: window_to_floor },
    Definition { id: "bim.measure.materials", name: "Material Quantities", abbreviation: "MatQ", icon: "emoji:⚖️", summary: "Net volume and mass per material from layers or material", group: "Measure", inputs: &[("model", Element(MODELS))], outputs: &[("materials", &["list"]), ("volumes", &["list"]), ("masses", &["list"])], run: materials },
    Definition { id: "bim.measure.storyAreas", name: "Story Areas", abbreviation: "StAr", icon: "emoji:🧾️", summary: "Gross: slab area; net: spaces, else gross minus walls, columns", group: "Measure", inputs: &[("building", Element(BUILT))], outputs: &[("names", &["list"]), ("gross", &["list"]), ("net", &["list"]), ("grossTotal", &["number"]), ("netTotal", &["number"])], run: story_areas },
];
