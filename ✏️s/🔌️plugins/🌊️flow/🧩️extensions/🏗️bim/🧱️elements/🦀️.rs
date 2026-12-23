//! 🧱️ Element constructors: every element is a tagged record with a stable id, named like the BIM model artifact where it has an equivalent.

use super::model::{derived_id, Data};
use super::operator::{Arguments, Definition, Outputs, Run, Type};
use Type::{Number, Optional, Text};

pub const MATERIAL: &[&str] = &["material"];
const CATEGORIES: [&str; 9] = ["Concrete", "Masonry", "Wood", "Metal", "Glass", "Insulation", "Finish", "Membrane", "Other"];

/// 🪪️ Completes a record with its name and its given or derived id.
pub fn identify(mut record: Data, name: &str, id: &str) -> Data {
    record.set("name", Data::text(name));
    let id = if id.is_empty() { derived_id(&record) } else { id.to_string() };
    record.set("id", Data::Text(id));
    record
}

fn element<'a>(args: &Arguments, kind: &'static str, fields: impl IntoIterator<Item = (&'a str, f64)>) -> Outputs {
    element_with(args, kind, fields.into_iter().map(|(key, value)| (key, Data::Number(value))).collect())
}

fn element_with(args: &Arguments, kind: &'static str, mut fields: Vec<(&str, Data)>) -> Outputs {
    if let Some(material) = args.optional("material", MATERIAL)? {
        fields.push(("material", material.clone()));
    }
    Ok(vec![(kind, identify(Data::record(kind, fields), args.text("name")?, args.text("id")?))])
}

fn placement(args: &Arguments) -> Result<[(&'static str, f64); 3], String> {
    Ok([("x", args.number("x")?), ("y", args.number("y")?), ("angle", args.number("angle")?)])
}

fn sizes(args: &Arguments, keys: &[&'static str]) -> Result<Vec<(&'static str, f64)>, String> {
    keys.iter().map(|key| Ok((*key, args.positive(key)?))).collect()
}

fn placed(args: &Arguments, kind: &'static str, keys: &[&'static str], extra: &[&'static str]) -> Outputs {
    let mut fields = sizes(args, keys)?;
    fields.extend(placement(args)?);
    for &key in extra {
        fields.push((key, args.number(key)?));
    }
    element(args, kind, fields)
}

fn material(args: &Arguments) -> Outputs {
    let fields = vec![
        ("density", Data::Number(args.positive("density")?)),
        ("conductivity", Data::Number(args.non_negative("conductivity")?)),
        ("strength", Data::Number(args.non_negative("strength")?)),
        ("specificHeat", Data::Number(args.non_negative("specificHeat")?)),
        ("category", Data::text(args.choice("category", &CATEGORIES)?)),
    ];
    let name = args.text("name")?;
    if name.is_empty() {
        return Err("name of a material must not be empty".into());
    }
    Ok(vec![("material", identify(Data::record("material", fields), name, ""))])
}

fn space(args: &Arguments) -> Outputs {
    let fields = vec![
        ("area", Data::Number(args.positive("area")?)),
        ("height", Data::Number(args.positive("height")?)),
        ("x", Data::Number(args.number("x")?)),
        ("y", Data::Number(args.number("y")?)),
        ("width", Data::Number(args.non_negative("width")?)),
        ("number", Data::text(args.text("number")?)),
        ("usage", Data::text(args.text("usage")?)),
    ];
    Ok(vec![("space", identify(Data::record("space", fields), args.text("name")?, args.text("id")?))])
}

fn wall(args: &Arguments) -> Outputs {
    placed(args, "wall", &["length", "height", "thickness"], &[])
}

fn slab(args: &Arguments) -> Outputs {
    placed(args, "slab", &["width", "depth", "thickness"], &[])
}

fn column(args: &Arguments) -> Outputs {
    placed(args, "column", &["width", "depth", "height"], &[])
}

fn hosted(args: &Arguments, kind: &'static str) -> Result<Vec<(&'static str, Data)>, String> {
    let mut fields: Vec<(&str, Data)> = sizes(args, &["width", "height"])?.into_iter().map(|(key, value)| (key, Data::Number(value))).collect();
    fields.push(("offset", Data::Number(args.non_negative("offset")?)));
    if kind != "door" {
        fields.push(("sill", Data::Number(args.non_negative("sill")?)));
    } else {
        fields.push(("sill", Data::Number(0.0)));
    }
    Ok(fields)
}

fn window(args: &Arguments) -> Outputs {
    element_with(args, "window", hosted(args, "window")?)
}

fn door(args: &Arguments) -> Outputs {
    let mut fields = hosted(args, "door")?;
    fields.push(("leaves", Data::text(args.choice("leaves", &["Single", "Double"])?)));
    element_with(args, "door", fields)
}

fn opening(args: &Arguments) -> Outputs {
    element_with(args, "opening", hosted(args, "opening")?)
}

fn beam(args: &Arguments) -> Outputs {
    placed(args, "beam", &["length", "width", "depth"], &["z"])
}

fn roof(args: &Arguments) -> Outputs {
    let shape = args.choice("shape", &["flat", "gable", "hip"])?;
    let pitch = args.non_negative("pitch")?;
    if pitch >= 89.0 {
        return Err("pitch must be below 89 degrees".into());
    }
    let overhang = args.non_negative("overhang")?;
    let (width, depth) = (args.positive("width")?, args.positive("depth")?);
    let span = match shape {
        "gable" => depth + 2.0 * overhang,
        "hip" => width.min(depth) + 2.0 * overhang,
        _ => 0.0,
    };
    let mut fields: Vec<(&str, Data)> = vec![
        ("width", Data::Number(width)),
        ("depth", Data::Number(depth)),
        ("thickness", Data::Number(args.positive("thickness")?)),
        ("shape", Data::text(shape)),
        ("pitch", Data::Number(if shape == "flat" { 0.0 } else { pitch })),
        ("overhang", Data::Number(overhang)),
        ("rise", Data::Number(span / 2.0 * pitch.to_radians().tan())),
        ("z", Data::Number(args.number("z")?)),
    ];
    fields.extend(placement(args)?.map(|(key, value)| (key, Data::Number(value))));
    element_with(args, "roof", fields)
}

fn stair(args: &Arguments) -> Outputs {
    let (rise, most, tread) = (args.positive("rise")?, args.positive("maxRiser")?, args.positive("tread")?);
    let risers = (rise / most - 1e-9).ceil().max(1.0);
    if risers > 10_000.0 {
        return Err("the stair needs more than 10000 risers".into());
    }
    let mut fields = vec![("width", args.positive("width")?), ("rise", rise), ("maxRiser", most), ("tread", tread), ("risers", risers), ("riser", rise / risers), ("going", (risers - 1.0) * tread)];
    fields.extend(placement(args)?);
    element(args, "stair", fields)
}

fn railing(args: &Arguments) -> Outputs {
    let mut fields = sizes(args, &["length", "height", "postSpacing"])?;
    let posts = (args.positive("length")? / args.positive("postSpacing")? - 1e-9).ceil().max(1.0) + 1.0;
    fields.push(("posts", posts));
    fields.extend(placement(args)?);
    element(args, "railing", fields)
}

fn curtain_wall(args: &Arguments) -> Outputs {
    let mut fields = sizes(args, &["length", "height", "thickness", "uSpacing", "vSpacing"])?;
    let bays = |extent: &str, spacing: &str| Ok::<f64, String>((args.positive(extent)? / args.positive(spacing)? - 1e-9).ceil().max(1.0));
    let panels = bays("length", "uSpacing")? * bays("height", "vSpacing")?;
    fields.push(("panels", panels));
    fields.extend(placement(args)?);
    element(args, "curtainWall", fields)
}

fn foundation(args: &Arguments) -> Outputs {
    placed(args, "foundation", &["width", "depth", "thickness"], &["z"])
}

fn furniture(args: &Arguments) -> Outputs {
    let type_name = args.text("typeName")?;
    if type_name.is_empty() {
        return Err("typeName must not be empty".into());
    }
    let mut fields: Vec<(&str, Data)> = sizes(args, &["width", "depth", "height"])?.into_iter().map(|(key, value)| (key, Data::Number(value))).collect();
    fields.extend(placement(args)?.map(|(key, value)| (key, Data::Number(value))));
    fields.push(("typeName", Data::text(type_name)));
    element_with(args, "furniture", fields)
}

macro_rules! element_definition {
    ($kind:literal, $name:literal, $abbreviation:literal, $icon:literal, $summary:literal, $run:ident, [$($input:tt)*]) => {
        Definition { id: concat!("bim.element.", $kind), name: $name, abbreviation: $abbreviation, icon: $icon, summary: $summary, group: "Elements", inputs: &[$($input)*], outputs: &[($kind, &[$kind])], run: Run::Bounded($run) }
    };
}

pub static DEFINITIONS: &[Definition] = &[
    element_definition!("material", "Material", "Mat", "emoji:🧪️", "Defines a building material", material, [("name", Text("Concrete")), ("density", Number(2400.0)), ("conductivity", Number(1.4)), ("strength", Number(30.0)), ("specificHeat", Number(1000.0)), ("category", Text("Concrete"))]),
    element_definition!("space", "Space", "Spc", "emoji:🏠️", "Defines an occupiable space; width 0 leaves it unplaced", space, [("name", Text("Space")), ("area", Number(20.0)), ("height", Number(2.8)), ("x", Number(0.0)), ("y", Number(0.0)), ("width", Number(0.0)), ("number", Text("")), ("usage", Text("")), ("id", Text(""))]),
    element_definition!("wall", "Wall", "Wall", "emoji:🧱️", "Defines a wall from its start point, direction and size", wall, [("length", Number(4.0)), ("height", Number(2.8)), ("thickness", Number(0.2)), ("x", Number(0.0)), ("y", Number(0.0)), ("angle", Number(0.0)), ("material", Optional(MATERIAL)), ("name", Text("")), ("id", Text(""))]),
    element_definition!("slab", "Slab", "Slab", "emoji:🫓️", "Defines a rectangular slab from its corner and size", slab, [("width", Number(10.0)), ("depth", Number(8.0)), ("thickness", Number(0.25)), ("x", Number(0.0)), ("y", Number(0.0)), ("angle", Number(0.0)), ("material", Optional(MATERIAL)), ("name", Text("")), ("id", Text(""))]),
    element_definition!("column", "Column", "Col", "emoji:🏛️", "Defines a rectangular column at a point", column, [("width", Number(0.4)), ("depth", Number(0.4)), ("height", Number(3.0)), ("x", Number(0.0)), ("y", Number(0.0)), ("angle", Number(0.0)), ("material", Optional(MATERIAL)), ("name", Text("")), ("id", Text(""))]),
    element_definition!("window", "Window", "Win", "emoji:🪟️", "Defines a window by size, sill and offset in its host", window, [("width", Number(1.2)), ("height", Number(1.4)), ("sill", Number(0.9)), ("offset", Number(0.5)), ("name", Text("")), ("id", Text(""))]),
    element_definition!("beam", "Beam", "Beam", "emoji:➖️", "Defines a rectangular beam along an axis", beam, [("length", Number(4.0)), ("width", Number(0.3)), ("depth", Number(0.5)), ("x", Number(0.0)), ("y", Number(0.0)), ("z", Number(3.0)), ("angle", Number(0.0)), ("material", Optional(MATERIAL)), ("name", Text("")), ("id", Text(""))]),
    element_definition!("door", "Door", "Door", "emoji:🚪️", "Defines a door by size and offset in its host", door, [("width", Number(0.9)), ("height", Number(2.1)), ("offset", Number(0.5)), ("leaves", Text("Single")), ("name", Text("")), ("id", Text(""))]),
    element_definition!("opening", "Opening", "Open", "emoji:🕳️", "Defines a void in a wall, slab or roof", opening, [("width", Number(1.0)), ("height", Number(1.0)), ("sill", Number(0.0)), ("offset", Number(0.5)), ("name", Text("")), ("id", Text(""))]),
    element_definition!("roof", "Roof", "Roof", "emoji:🔺️", "Defines a flat, gable or hip roof over a rectangle", roof, [("width", Number(10.0)), ("depth", Number(8.0)), ("thickness", Number(0.3)), ("shape", Text("gable")), ("pitch", Number(30.0)), ("overhang", Number(0.5)), ("x", Number(0.0)), ("y", Number(0.0)), ("z", Number(3.0)), ("angle", Number(0.0)), ("material", Optional(MATERIAL)), ("name", Text("")), ("id", Text(""))]),
    element_definition!("stair", "Stair", "Step", "emoji:🪜️", "Defines a straight stair with risers below the maximum", stair, [("width", Number(1.2)), ("rise", Number(3.0)), ("maxRiser", Number(0.19)), ("tread", Number(0.28)), ("x", Number(0.0)), ("y", Number(0.0)), ("angle", Number(0.0)), ("name", Text("")), ("id", Text(""))]),
    element_definition!("railing", "Railing", "Rail", "emoji:🚧️", "Defines a railing with posts at most one spacing apart", railing, [("length", Number(4.0)), ("height", Number(1.1)), ("postSpacing", Number(1.2)), ("x", Number(0.0)), ("y", Number(0.0)), ("angle", Number(0.0)), ("name", Text("")), ("id", Text(""))]),
    element_definition!("curtainWall", "Curtain Wall", "CWal", "emoji:🔲️", "Defines a glazed curtain wall with a panel grid", curtain_wall, [("length", Number(6.0)), ("height", Number(3.0)), ("thickness", Number(0.1)), ("uSpacing", Number(1.5)), ("vSpacing", Number(3.0)), ("x", Number(0.0)), ("y", Number(0.0)), ("angle", Number(0.0)), ("material", Optional(MATERIAL)), ("name", Text("")), ("id", Text(""))]),
    element_definition!("foundation", "Foundation", "Fdn", "emoji:⚓️", "Defines a rectangular foundation pad", foundation, [("width", Number(1.5)), ("depth", Number(1.5)), ("thickness", Number(0.5)), ("x", Number(0.0)), ("y", Number(0.0)), ("z", Number(-0.5)), ("angle", Number(0.0)), ("material", Optional(MATERIAL)), ("name", Text("")), ("id", Text(""))]),
    element_definition!("furniture", "Furniture", "Furn", "emoji:🪑️", "Defines a piece of furniture of a named type", furniture, [("typeName", Text("Chair")), ("width", Number(0.5)), ("depth", Number(0.5)), ("height", Number(0.9)), ("x", Number(0.0)), ("y", Number(0.0)), ("angle", Number(0.0)), ("name", Text("")), ("id", Text(""))]),
];
