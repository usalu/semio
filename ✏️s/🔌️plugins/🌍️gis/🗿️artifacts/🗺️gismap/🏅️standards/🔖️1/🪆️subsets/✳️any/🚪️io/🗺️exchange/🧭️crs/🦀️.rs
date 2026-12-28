//! 🧭️ The coordinate system a map file header names, converted to the map's WGS84 by the shared geodetic projection.
use semio_framework_surface::terrain::geodetic_projection::CoordinateSystem;
use serde_json::Value;

/// 📏️ Degrees rounded to a tenth of a millimetre on the ground.
fn rounded(degrees: f64) -> f64 {
    (degrees * 1e9).round() / 1e9
}

/// 🌍️ Turns `[x, y, …]` of `system` into `[longitude, latitude, …]`; heights stay as they are.
pub fn to_wgs84(system: CoordinateSystem, position: &mut [f64]) {
    if system != CoordinateSystem::Geographic {
        if let [x, y, ..] = position {
            [*x, *y] = system.to_geographic([*x, *y]).map(rounded);
        }
    }
}

fn reproject(value: &mut Value, system: CoordinateSystem) {
    match value {
        Value::Array(items) if items.first().is_some_and(Value::is_number) => {
            let mut position: Vec<f64> = items.iter().filter_map(Value::as_f64).collect();
            if position.len() == items.len() && position.len() > 1 {
                to_wgs84(system, &mut position);
                *items = position.into_iter().map(Value::from).collect();
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| reproject(item, system)),
        _ => {}
    }
}

fn reproject_members(value: &mut Value, system: CoordinateSystem) {
    match value {
        Value::Object(members) => {
            members.remove("bbox");
            for (name, member) in members.iter_mut() {
                match name.as_str() {
                    "coordinates" => reproject(member, system),
                    "features" | "geometries" | "geometry" => reproject_members(member, system),
                    _ => {}
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| reproject_members(item, system)),
        _ => {}
    }
}

/// 🌍️ A GeoJSON document whose `crs` member names a projected system, converted to WGS84 without that member. `None`
/// leaves the file to the GeoJSON reader; an unknown system is refused under its name.
pub fn geojson_to_wgs84(document: &mut Value) -> Result<bool, String> {
    let Some(name) = document.get("crs").and_then(|crs| crs.get("properties")).and_then(|properties| properties.get("name")).and_then(Value::as_str) else { return Ok(false) };
    let system = CoordinateSystem::from_name(name)?;
    if system == CoordinateSystem::Geographic {
        return Ok(false);
    }
    if let Value::Object(members) = document {
        members.remove("crs");
    }
    reproject_members(document, system);
    Ok(true)
}
