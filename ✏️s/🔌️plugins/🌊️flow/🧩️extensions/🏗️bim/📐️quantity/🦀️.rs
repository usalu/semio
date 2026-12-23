//! 📐️ Quantity take-off: areas, volumes, lengths, ratios and material amounts; the rule of each is its summary.

use super::model::{gross_area, net_area, volume, walk, Data, Pace};
use super::operator::{growing, number, text, Arguments, Definition, Outputs, Type, MODELS};
use std::collections::BTreeMap;
use Type::{Element, Text};

const BUILT: &[&str] = &["site", "building"];

async fn nodes<'a>(args: &'a Arguments, key: &str, kinds: &[&str], pace: &mut Pace) -> Result<Vec<&'a Data>, String> {
    Ok(walk(args.element(key, kinds)?, pace).await?.into_iter().map(|visit| visit.node).collect())
}

/// 🧾️ Gross and net floor area of one story.
struct Floor {
    slabs: bool,
    gross: f64,
    net: f64,
    spaces: f64,
}

async fn floor(story: &Data, pace: &mut Pace) -> Result<Floor, String> {
    let parts: Vec<&Data> = walk(story, pace).await?.into_iter().map(|visit| visit.node).collect();
    let sum = |kind: &str, value: fn(&Data) -> f64| parts.iter().filter(|part| part.kind() == kind).map(|part| value(part)).sum::<f64>();
    let slabs = parts.iter().any(|part| part.kind() == "slab");
    let spaced = parts.iter().any(|part| part.kind() == "space");
    let spaces = sum("space", |part| part.number("area"));
    let solids = sum("wall", |part| part.number("length") * part.number("thickness")) + sum("column", |part| part.number("width") * part.number("depth"));
    let gross = if slabs { sum("slab", |part| part.number("width") * part.number("depth")) } else { spaces + solids };
    let net = if spaced { spaces } else { (gross - solids).max(0.0) };
    Ok(Floor { slabs, gross, net, spaces })
}

async fn floors<'a>(args: &'a Arguments, key: &str, kinds: &[&str], pace: &mut Pace) -> Result<Vec<(&'a Data, Floor)>, String> {
    let mut floors = Vec::new();
    for story in nodes(args, key, kinds, pace).await?.into_iter().filter(|node| node.kind() == "story") {
        floors.push((story, floor(story, pace).await?));
    }
    Ok(floors)
}

fn enclosed(story: &Floor) -> f64 {
    if story.slabs { story.gross } else { story.spaces }
}

async fn floor_area(args: &Arguments, pace: &mut Pace) -> Outputs {
    let total: f64 = floors(args, "building", &["building"], pace).await?.iter().map(|(_, floor)| enclosed(floor)).sum();
    Ok(vec![("floorArea", number(total))])
}

async fn gross_volume(args: &Arguments, pace: &mut Pace) -> Outputs {
    let total: f64 = floors(args, "building", &["building"], pace).await?.iter().map(|(story, floor)| enclosed(floor) * story.number("height")).sum();
    Ok(vec![("grossVolume", number(total))])
}

async fn measured(args: &Arguments, measure: fn(&Data, bool) -> Option<f64>, what: &str, pace: &mut Pace) -> Outputs {
    let kind = args.text("type")?;
    let (mut gross, mut net, mut count) = (0.0, 0.0, 0_usize);
    for element in nodes(args, "model", MODELS, pace).await?.into_iter().filter(|node| node.kind() == kind) {
        pace.tick().await;
        let value = |net: bool| measure(element, net).ok_or_else(|| format!("{kind} has no {what}"));
        gross += value(false)?;
        net += value(true)?;
        count += 1;
    }
    Ok(vec![("gross", number(gross)), ("net", number(net)), ("count", number(count as f64))])
}

async fn area(args: &Arguments, pace: &mut Pace) -> Outputs {
    measured(args, |element, net| if net { net_area(element) } else { gross_area(element) }, "face area", pace).await
}

async fn solid(args: &Arguments, pace: &mut Pace) -> Outputs {
    measured(args, |element, net| volume(element, if net { net_area } else { gross_area }), "volume", pace).await
}

async fn wall_length(args: &Arguments, pace: &mut Pace) -> Outputs {
    let walls: Vec<&Data> = nodes(args, "model", MODELS, pace).await?.into_iter().filter(|node| node.kind() == "wall").collect();
    Ok(vec![("length", number(walls.iter().map(|wall| wall.number("length")).sum())), ("count", number(walls.len() as f64))])
}

async fn window_to_floor(args: &Arguments, pace: &mut Pace) -> Outputs {
    let kinds = &["site", "building", "story"];
    let windows: f64 = nodes(args, "model", kinds, pace).await?.iter().filter(|node| node.kind() == "window").map(|window| window.number("width") * window.number("height")).sum();
    let floor: f64 = floors(args, "model", kinds, pace).await?.iter().map(|(_, floor)| floor.gross).sum();
    if floor <= 0.0 {
        return Err("the model has no floor area".into());
    }
    Ok(vec![("ratio", number(windows / floor)), ("windowArea", number(windows)), ("floorArea", number(floor))])
}

async fn materials(args: &Arguments, pace: &mut Pace) -> Outputs {
    let mut totals: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    let mut add = |material: &Data, amount: f64| {
        let total = totals.entry(material.string("name").to_string()).or_default();
        total.0 += amount;
        total.1 += amount * material.number("density");
    };
    for element in nodes(args, "model", MODELS, pace).await? {
        pace.tick().await;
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

async fn story_areas(args: &Arguments, pace: &mut Pace) -> Outputs {
    let floors = floors(args, "building", BUILT, pace).await?;
    Ok(vec![
        ("names", Data::list(floors.iter().map(|(story, _)| text(story.string("name"))))),
        ("gross", Data::list(floors.iter().map(|(_, floor)| number(floor.gross)))),
        ("net", Data::list(floors.iter().map(|(_, floor)| number(floor.net)))),
        ("grossTotal", number(floors.iter().map(|(_, floor)| floor.gross).sum())),
        ("netTotal", number(floors.iter().map(|(_, floor)| floor.net).sum())),
    ])
}

pub static DEFINITIONS: &[Definition] = &[
    Definition { id: "bim.measure.floorArea", name: "Floor Area", abbreviation: "FlAr", icon: "emoji:📐️", summary: "Slab area per story, or space areas without a slab, summed", group: "Measure", inputs: &[("building", Element(&["building"]))], outputs: &[("floorArea", &["number"])], run: growing!(floor_area) },
    Definition { id: "bim.measure.grossVolume", name: "Gross Volume", abbreviation: "GVol", icon: "emoji:📦️", summary: "Floor area times story height, summed over stories", group: "Measure", inputs: &[("building", Element(&["building"]))], outputs: &[("grossVolume", &["number"])], run: growing!(gross_volume) },
    Definition { id: "bim.measure.area", name: "Element Area", abbreviation: "ElAr", icon: "emoji:🟥️", summary: "Gross face area; net deducts the openings placed in it", group: "Measure", inputs: &[("model", Element(MODELS)), ("type", Text("wall"))], outputs: &[("gross", &["number"]), ("net", &["number"]), ("count", &["number"])], run: growing!(area) },
    Definition { id: "bim.measure.volume", name: "Element Volume", abbreviation: "ElVo", icon: "emoji:🧊️", summary: "Gross solid volume; net deducts openings times thickness", group: "Measure", inputs: &[("model", Element(MODELS)), ("type", Text("wall"))], outputs: &[("gross", &["number"]), ("net", &["number"]), ("count", &["number"])], run: growing!(solid) },
    Definition { id: "bim.measure.wallLength", name: "Wall Length", abbreviation: "WLen", icon: "emoji:📏️", summary: "Sum of the axis lengths of all walls", group: "Measure", inputs: &[("model", Element(MODELS))], outputs: &[("length", &["number"]), ("count", &["number"])], run: growing!(wall_length) },
    Definition { id: "bim.measure.windowToFloor", name: "Window To Floor", abbreviation: "WFR", icon: "emoji:🌞️", summary: "Window area divided by gross floor area", group: "Measure", inputs: &[("model", Element(&["site", "building", "story"]))], outputs: &[("ratio", &["number"]), ("windowArea", &["number"]), ("floorArea", &["number"])], run: growing!(window_to_floor) },
    Definition { id: "bim.measure.materials", name: "Material Quantities", abbreviation: "MatQ", icon: "emoji:⚖️", summary: "Net volume and mass per material from layers or material", group: "Measure", inputs: &[("model", Element(MODELS))], outputs: &[("materials", &["list"]), ("volumes", &["list"]), ("masses", &["list"])], run: growing!(materials) },
    Definition { id: "bim.measure.storyAreas", name: "Story Areas", abbreviation: "StAr", icon: "emoji:🧾️", summary: "Gross: slab area; net: spaces, else gross minus walls, columns", group: "Measure", inputs: &[("building", Element(BUILT))], outputs: &[("names", &["list"]), ("gross", &["list"]), ("net", &["list"]), ("grossTotal", &["number"]), ("netTotal", &["number"])], run: growing!(story_areas) },
];
