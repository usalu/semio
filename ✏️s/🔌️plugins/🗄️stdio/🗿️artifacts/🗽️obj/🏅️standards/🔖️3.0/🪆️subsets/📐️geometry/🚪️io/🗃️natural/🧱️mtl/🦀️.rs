//! 🧱️ Wavefront MTL material libraries and the per-face material assignment of an OBJ snapshot.
//! <https://paulbourke.net/dataformats/mtl/>

use crate::schema::snapshot::ObjSnapshot;

/// 🎨️ One `newmtl` block. `dissolve` is `d` (or `1 - Tr`); `roughness` and `metallic` are the `Pr`/`Pm` PBR statements.
/// Statements this model does not interpret stay verbatim in `unknown`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjMaterial {
    pub name: String,
    pub diffuse: Option<[f64; 3]>,
    pub dissolve: Option<f64>,
    pub diffuse_map: Option<ObjTextureMap>,
    pub roughness: Option<f64>,
    pub metallic: Option<f64>,
    pub unknown: Vec<String>,
}

/// 🗺️ A `map_Kd` reference: the options kept verbatim and the file name, which may contain spaces.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjTextureMap {
    pub options: Vec<String>,
    pub path: String,
}

/// 📚️ One `.mtl` file: statements before the first `newmtl`, then the materials in file order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjMaterialLibrary {
    pub preamble: Vec<String>,
    pub materials: Vec<ObjMaterial>,
}

/// 📥️ Reads `.mtl` text. A value statement outside a `newmtl` block or with a non-finite value is refused with its line number.
pub fn parse_mtl(text: &str) -> Result<ObjMaterialLibrary, String> {
    let mut library = ObjMaterialLibrary::default();
    for (number, line) in text.strip_prefix('\u{feff}').unwrap_or(text).lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let fail = |reason: &str| format!("mtl line {}: {reason}", number + 1);
        let (keyword, rest) = line.split_once(char::is_whitespace).map_or((line, ""), |(keyword, rest)| (keyword, rest.trim()));
        if keyword == "newmtl" {
            if rest.is_empty() {
                return Err(fail("newmtl without a name"));
            }
            library.materials.push(ObjMaterial { name: rest.to_owned(), ..ObjMaterial::default() });
            continue;
        }
        let numbers = || rest.split_whitespace().map(|token| token.parse::<f64>().ok().filter(|value| value.is_finite()).ok_or_else(|| fail("expected a finite number"))).collect::<Result<Vec<f64>, String>>();
        let number_of = || match numbers()?.as_slice() {
            [value] => Ok(*value),
            _ => Err(fail("expected one number")),
        };
        let interpreted = matches!(keyword, "Kd" | "d" | "Tr" | "Pr" | "Pm" | "map_Kd") && !(keyword == "Kd" && (rest.starts_with("spectral") || rest.starts_with("xyz"))) && !(keyword == "d" && rest.starts_with("-halo"));
        let Some(material) = library.materials.last_mut() else {
            if interpreted {
                return Err(fail("statement before the first newmtl"));
            }
            library.preamble.push(line.to_owned());
            continue;
        };
        if !interpreted {
            material.unknown.push(line.to_owned());
            continue;
        }
        match keyword {
            "Kd" => {
                material.diffuse = Some(match numbers()?.as_slice() {
                    [r] => [*r; 3],
                    [r, g, b] => [*r, *g, *b],
                    _ => return Err(fail("Kd takes one or three numbers")),
                })
            }
            "d" => material.dissolve = Some(number_of()?),
            "Tr" => material.dissolve = Some(1.0 - number_of()?),
            "Pr" => material.roughness = Some(number_of()?),
            "Pm" => material.metallic = Some(number_of()?),
            _ => material.diffuse_map = Some(parse_texture_map(rest).ok_or_else(|| fail("map_Kd without a file name"))?),
        }
    }
    Ok(library)
}

fn parse_texture_map(rest: &str) -> Option<ObjTextureMap> {
    let mut remaining = rest;
    let mut options = Vec::new();
    let next = |text: &str| -> (String, usize) {
        let token = text.split_whitespace().next().unwrap_or("");
        (token.to_owned(), token.len())
    };
    while remaining.starts_with('-') {
        let (flag, length) = next(remaining);
        let (least, most) = match flag.as_str() {
            "-o" | "-s" | "-t" => (1, 3),
            "-mm" => (2, 2),
            "-blendu" | "-blendv" | "-boost" | "-texres" | "-clamp" | "-bm" | "-imfchan" | "-type" | "-cc" => (1, 1),
            _ => break,
        };
        options.push(flag);
        remaining = remaining[length..].trim_start();
        for taken in 0..most {
            let (value, length) = next(remaining);
            if value.is_empty() || (taken >= least && value.parse::<f64>().is_err()) {
                break;
            }
            options.push(value);
            remaining = remaining[length..].trim_start();
        }
    }
    (!remaining.is_empty()).then(|| ObjTextureMap { options, path: remaining.to_owned() })
}

/// 📤️ Writes `.mtl` text that [`parse_mtl`] reads back to the same library.
pub fn write_mtl(library: &ObjMaterialLibrary) -> String {
    let mut lines = library.preamble.clone();
    for material in &library.materials {
        lines.push(format!("newmtl {}", material.name));
        if let Some([r, g, b]) = material.diffuse {
            lines.push(format!("Kd {r} {g} {b}"));
        }
        lines.extend(material.dissolve.map(|value| format!("d {value}")));
        lines.extend(material.roughness.map(|value| format!("Pr {value}")));
        lines.extend(material.metallic.map(|value| format!("Pm {value}")));
        if let Some(map) = &material.diffuse_map {
            lines.push(format!("map_Kd {}", map.options.iter().chain([&map.path]).cloned().collect::<Vec<_>>().join(" ")));
        }
        lines.extend(material.unknown.iter().cloned());
    }
    lines.into_iter().map(|line| line + "\n").collect()
}

/// 🖌️ The `usemtl` name active on each face of `snapshot`, index-aligned with `faces`.
pub fn face_materials(snapshot: &ObjSnapshot) -> Vec<Option<&str>> {
    let mut assigned = vec![None; snapshot.faces.len()];
    for range in &snapshot.usemtl {
        let from = usize::try_from(range.face_index_from).unwrap_or(usize::MAX).min(assigned.len());
        assigned[from..].fill(Some(range.material.as_str()));
    }
    assigned
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
