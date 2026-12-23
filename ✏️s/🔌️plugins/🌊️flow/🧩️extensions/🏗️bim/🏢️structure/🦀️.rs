//! 🏢️ Spatial structure: assembly, site, grid, storeys, zones, groups and placing one element relative to another.

use super::elements::identify;
use super::model::{copies, face, id_of, outside, overlap, rectangle, Data, Pace, OPENINGS};
use super::operator::{growing, number, text, Arguments, Definition, Outputs, Type, ANY, ELEMENTS};
use Type::{Element, List, Number, Text, Variadic};

const PARTS: &[&str] = &["space", "wall", "slab", "column", "window", "beam", "door", "opening", "roof", "stair", "railing", "curtainWall", "foundation", "furniture", "group", "zone"];
const PLACEABLE: &[&str] = &["space", "wall", "slab", "column", "window", "beam", "door", "opening", "roof", "stair", "railing", "curtainWall", "foundation", "furniture"];
const HOSTS: &[&str] = &["wall", "slab", "roof", "curtainWall", "column", "beam", "foundation", "space", "furniture", "stair"];
const GRID_LIMIT: usize = 200;

async fn split(items: Vec<&Data>, pace: &mut Pace) -> (Vec<Data>, Vec<Data>) {
    let (spaces, elements): (Vec<&Data>, Vec<&Data>) = items.into_iter().partition(|item| item.kind() == "space");
    (copies(elements, pace).await, copies(spaces, pace).await)
}

fn story_record(name: &str, elevation: f64, height: f64, level: Option<usize>, elements: Vec<Data>, spaces: Vec<Data>) -> Data {
    let mut story = Data::record("story", [("elevation", Data::Number(elevation)), ("height", Data::Number(height))]);
    if let Some(level) = level {
        story.set("level", Data::Integer(level as i64));
    }
    let mut story = identify(story, name, "");
    story.set("elements", Data::list(elements));
    story.set("spaces", Data::list(spaces));
    story
}

async fn story(args: &Arguments, pace: &mut Pace) -> Outputs {
    let (elements, spaces) = split(args.elements("elements", PARTS)?, pace).await;
    let mut story = story_record(args.text("name")?, args.number("elevation")?, args.positive("height")?, None, elements, spaces);
    if let Some(slab) = args.optional("slab", &["slab"])? {
        story.set("slab", slab.copy(pace).await);
    }
    Ok(vec![("story", story)])
}

async fn building(args: &Arguments, pace: &mut Pace) -> Outputs {
    let stories = copies(args.elements("stories", &["story"])?, pace).await;
    let mut building = identify(Data::record("building", []), args.text("name")?, "");
    building.set("stories", Data::list(stories));
    Ok(vec![("building", building)])
}

async fn site(args: &Arguments, pace: &mut Pace) -> Outputs {
    let (latitude, longitude) = (args.number("latitude")?, args.number("longitude")?);
    if latitude.abs() > 90.0 || longitude.abs() > 180.0 {
        return Err("latitude must be within 90 and longitude within 180 degrees".into());
    }
    let buildings = copies(args.elements("buildings", &["building"])?, pace).await;
    let fields = [("latitude", latitude), ("longitude", longitude), ("elevation", args.number("elevation")?), ("trueNorth", args.number("trueNorth")?)].map(|(key, value)| (key, Data::Number(value)));
    let mut site = identify(Data::record("site", fields), args.text("name")?, "");
    site.set("buildings", Data::list(buildings));
    Ok(vec![("site", site)])
}

fn axis_label(index: usize) -> String {
    let letter = char::from(b'A' + (index % 26) as u8);
    if index < 26 { letter.to_string() } else { format!("{}{letter}", axis_label(index / 26 - 1)) }
}

fn positions(args: &Arguments, key: &str, fallback: &[f64]) -> Result<Vec<f64>, String> {
    let spacings = args.numbers(key, fallback)?;
    if spacings.len() >= GRID_LIMIT {
        return Err(format!("{key} has more than {GRID_LIMIT} axes"));
    }
    if spacings.iter().any(|spacing| *spacing <= 0.0) {
        return Err(format!("{key} must be greater than zero"));
    }
    Ok(std::iter::once(0.0).chain(spacings.into_iter().scan(0.0, |sum, spacing| {
        *sum += spacing;
        Some(*sum)
    }))
    .collect())
}

fn point(x: f64, y: f64) -> Data {
    Data::record("point", [("x", Data::Number(x)), ("y", Data::Number(y)), ("z", Data::Number(0.0))])
}

async fn grid(args: &Arguments, pace: &mut Pace) -> Outputs {
    let (xs, ys) = (positions(args, "xSpacings", &[6.0, 6.0])?, positions(args, "ySpacings", &[5.0])?);
    let extension = args.non_negative("extension")?;
    let (right, top) = (xs[xs.len() - 1] + extension, ys[ys.len() - 1] + extension);
    let line = |label: String, start: (f64, f64), end: (f64, f64)| Data::record("gridLine", [("label", Data::Text(label)), ("start", point(start.0, start.1)), ("end", point(end.0, end.1))]);
    let mut lines = Vec::with_capacity(xs.len() + ys.len());
    for (index, x) in xs.iter().enumerate() {
        pace.tick().await;
        lines.push(line((index + 1).to_string(), (*x, -extension), (*x, top)));
    }
    for (index, y) in ys.iter().enumerate() {
        pace.tick().await;
        lines.push(line(axis_label(index), (-extension, *y), (right, *y)));
    }
    let grid = identify(Data::record("grid", [("lines", Data::list(lines))]), "", "");
    let (mut points, mut labels) = (Vec::with_capacity(xs.len() * ys.len()), Vec::with_capacity(xs.len() * ys.len()));
    for (row, y) in ys.iter().enumerate() {
        for (column, x) in xs.iter().enumerate() {
            pace.tick().await;
            points.push(point(*x, *y));
            labels.push(text(format!("{}/{}", axis_label(row), column + 1)));
        }
    }
    Ok(vec![("grid", grid), ("points", Data::list(points)), ("labels", Data::list(labels))])
}

async fn storeys(args: &Arguments, pace: &mut Pace) -> Outputs {
    let heights = args.numbers("heights", &[3.0, 3.0, 3.0])?;
    if heights.iter().any(|height| *height <= 0.0) {
        return Err("heights must be greater than zero".into());
    }
    if heights.len() > 500 {
        return Err("heights has more than 500 storeys".into());
    }
    let (prefix, mut elevation) = (args.text("prefix")?, args.number("base")?);
    let mut stories = Vec::new();
    let mut elevations = Vec::new();
    for (level, height) in heights.into_iter().enumerate() {
        pace.tick().await;
        stories.push(story_record(format!("{prefix} {level}").trim(), elevation, height, Some(level), Vec::new(), Vec::new()));
        elevations.push(number(elevation));
        elevation += height;
    }
    Ok(vec![("stories", Data::list(stories)), ("elevations", Data::list(elevations))])
}

async fn populate(args: &Arguments, pace: &mut Pace) -> Outputs {
    let original = args.element("story", &["story"])?;
    let added = args.elements("elements", PARTS)?;
    let mut all = original.list_at("elements");
    all.extend(original.list_at("spaces"));
    all.extend(added);
    let (elements, spaces) = split(all, pace).await;
    let mut story = Data::record("story", []);
    for (key, value) in original.entries() {
        if key != "elements" && key != "spaces" {
            story.set(key, value.copy(pace).await);
        }
    }
    story.set("elements", Data::list(elements));
    story.set("spaces", Data::list(spaces));
    Ok(vec![("populated", story)])
}

async fn zone(args: &Arguments, pace: &mut Pace) -> Outputs {
    let spaces = args.elements("spaces", &["space"])?;
    let (mut members, mut area) = (Vec::with_capacity(spaces.len()), 0.0);
    for space in spaces {
        pace.tick().await;
        members.push(text(id_of(space)));
        area += space.number("area");
    }
    let fields = [("category", Data::text(args.text("category")?)), ("members", Data::list(members)), ("area", Data::Number(area))];
    Ok(vec![("zone", identify(Data::record("zone", fields), args.text("name")?, ""))])
}

async fn group(args: &Arguments, pace: &mut Pace) -> Outputs {
    let mut members = Vec::new();
    for element in args.elements("elements", PARTS)? {
        pace.tick().await;
        members.push(text(id_of(element)));
    }
    let group = identify(Data::record("group", [("members", Data::list(members))]), args.text("name")?, "");
    Ok(vec![("group", group)])
}

async fn attach(host: &Data, child: &Data, pace: &mut Pace) -> Result<Data, String> {
    let hosted = host.list_at("hosted");
    let id = id_of(child);
    let opening = OPENINGS.contains(&child.kind());
    if let Some(overrun) = outside(child, host).filter(|_| opening) {
        return Err(overrun.sentence(child.kind(), host.kind()));
    }
    for other in &hosted {
        pace.tick().await;
        if id_of(other) == id {
            return Err(format!("{id} is already placed in this {}", host.kind()));
        }
        if opening && OPENINGS.contains(&other.kind()) && overlap(rectangle(child), rectangle(other)) {
            return Err(format!("{} overlaps {}", child.kind(), id_of(other)));
        }
    }
    let mut all = copies(hosted, pace).await;
    all.push(child.copy(pace).await);
    let mut result = host.copy(pace).await;
    result.set("hosted", Data::list(all));
    Ok(result)
}

async fn place(args: &Arguments, pace: &mut Pace) -> Outputs {
    let host = args.element("host", HOSTS)?;
    let mut child = args.element("element", PLACEABLE)?.copy(pace).await;
    let (along, across, up) = (args.number("along")?, args.number("across")?, args.number("up")?);
    let kind = child.kind().to_string();
    if OPENINGS.contains(&kind.as_str()) {
        let allowed: &[&str] = match kind.as_str() {
            "door" => &["wall", "curtainWall"],
            "window" => &["wall", "curtainWall", "roof"],
            _ => &["wall", "curtainWall", "roof", "slab"],
        };
        if !allowed.contains(&host.kind()) || face(host).is_none() {
            return Err(format!("{kind} cannot be placed in {}", host.kind()));
        }
        let vertical = matches!(host.kind(), "wall" | "curtainWall");
        child.set("offset", Data::Number(child.number("offset") + along));
        child.set("sill", Data::Number(child.number("sill") + if vertical { up } else { across }));
    } else {
        let (sine, cosine) = host.number("angle").to_radians().sin_cos();
        let (u, v) = (child.number("x") + along, child.number("y") + across);
        child.set("x", Data::Number(host.number("x") + u * cosine - v * sine));
        child.set("y", Data::Number(host.number("y") + u * sine + v * cosine));
        child.set("z", Data::Number(host.number("z") + child.number("z") + up));
        child.set("angle", Data::Number(host.number("angle") + child.number("angle")));
    }
    child.set("host", Data::Text(id_of(host)));
    let hosted = attach(host, &child, pace).await?;
    Ok(vec![("hosted", hosted), ("placed", child)])
}

pub static DEFINITIONS: &[Definition] = &[
    Definition { id: "bim.assemble.story", name: "Assemble Story", abbreviation: "Stry", icon: "emoji:🏢️", summary: "Assembles a story from elements, spaces and an optional slab", group: "Assembly", inputs: &[("elevation", Number(0.0)), ("height", Number(3.0)), ("slab", Type::Optional(&["slab"])), ("name", Text("")), ("elements", Variadic(PARTS))], outputs: &[("story", &["story"])], run: growing!(story) },
    Definition { id: "bim.assemble.building", name: "Assemble Building", abbreviation: "Bldg", icon: "emoji:🏗️", summary: "Assembles a building from stories", group: "Assembly", inputs: &[("name", Text("Building")), ("stories", Variadic(&["story"]))], outputs: &[("building", &["building"])], run: growing!(building) },
    Definition { id: "bim.structure.site", name: "Site", abbreviation: "Site", icon: "emoji:🌍️", summary: "Places buildings on a site with its geographic position", group: "Structure", inputs: &[("name", Text("Site")), ("latitude", Number(0.0)), ("longitude", Number(0.0)), ("elevation", Number(0.0)), ("trueNorth", Number(0.0)), ("buildings", List(&["building"]))], outputs: &[("site", &["site"])], run: growing!(site) },
    Definition { id: "bim.structure.grid", name: "Grid", abbreviation: "Grid", icon: "emoji:#️⃣", summary: "Builds axes from spacings and lists their crossings", group: "Structure", inputs: &[("xSpacings", List(&["number"])), ("ySpacings", List(&["number"])), ("extension", Number(1.0))], outputs: &[("grid", &["grid"]), ("points", &["list"]), ("labels", &["list"])], run: growing!(grid) },
    Definition { id: "bim.structure.storeys", name: "Storeys", abbreviation: "Lvls", icon: "emoji:📶️", summary: "Stacks empty stories from a list of heights", group: "Structure", inputs: &[("heights", List(&["number"])), ("base", Number(0.0)), ("prefix", Text("Level"))], outputs: &[("stories", &["list"]), ("elevations", &["list"])], run: growing!(storeys) },
    Definition { id: "bim.structure.populate", name: "Populate Story", abbreviation: "Fill", icon: "emoji:📥️", summary: "Adds elements and spaces to an existing story", group: "Structure", inputs: &[("story", Element(&["story"])), ("elements", List(PARTS))], outputs: &[("populated", &["story"])], run: growing!(populate) },
    Definition { id: "bim.structure.zone", name: "Zone", abbreviation: "Zone", icon: "emoji:🗺️", summary: "Groups spaces into a zone and sums their area", group: "Structure", inputs: &[("name", Text("Zone")), ("category", Text("Thermal")), ("spaces", List(&["space"]))], outputs: &[("zone", &["zone"])], run: growing!(zone) },
    Definition { id: "bim.structure.group", name: "Group", abbreviation: "Grp", icon: "emoji:🗂️", summary: "Names a set of elements by their ids", group: "Structure", inputs: &[("name", Text("Group")), ("elements", List(PARTS))], outputs: &[("group", &["group"])], run: growing!(group) },
    Definition { id: "bim.structure.place", name: "Place In Host", abbreviation: "Plce", icon: "emoji:📌️", summary: "Places an element relative to a host; openings must fit", group: "Structure", inputs: &[("host", Element(HOSTS)), ("element", Element(PLACEABLE)), ("along", Number(0.0)), ("across", Number(0.0)), ("up", Number(0.0))], outputs: &[("hosted", ANY), ("placed", PLACEABLE)], run: growing!(place) },
];
