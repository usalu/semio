//! 📜️ Recognises the system a file header names: a coordinate system URN or the well-known text of a `.prj` (OGC, ESRI and
//! WKT 2), by its EPSG authority or by datum, projection and parameters.
//! <https://docs.ogc.org/is/18-010r7/18-010r7.html>

use super::CoordinateSystem;

struct Node {
    keyword: String,
    text: Vec<String>,
    children: Vec<Node>,
}

impl Node {
    fn child(&self, keywords: &[&str]) -> Option<&Node> {
        self.children.iter().find(|child| keywords.contains(&child.keyword.as_str()))
    }

    fn find(&self, keywords: &[&str]) -> Option<&Node> {
        self.child(keywords).or_else(|| self.children.iter().find_map(|child| child.find(keywords)))
    }

    fn name(&self) -> &str {
        self.text.first().map_or("", String::as_str)
    }

    fn epsg(&self) -> Option<u32> {
        let authority = self.child(&["AUTHORITY", "ID"])?;
        authority.name().eq_ignore_ascii_case("EPSG").then(|| authority.text.get(1)?.parse().ok()).flatten()
    }

    fn parameter(&self, names: &[&str]) -> Option<f64> {
        let matches = |node: &&Node| node.keyword == "PARAMETER" && names.iter().any(|name| normal(node.name()) == *name);
        self.children.iter().find(matches).or_else(|| self.children.iter().find_map(|child| child.children.iter().find(matches))).and_then(|node| node.text.get(1)?.parse().ok())
    }
}

fn normal(name: &str) -> String {
    name.chars().filter(char::is_ascii_alphanumeric).map(|letter| letter.to_ascii_lowercase()).collect()
}

fn node(text: &[u8], at: &mut usize, depth: usize) -> Option<Node> {
    let skip = |at: &mut usize| {
        while text.get(*at).is_some_and(u8::is_ascii_whitespace) {
            *at += 1;
        }
    };
    skip(at);
    let start = *at;
    while text.get(*at).is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_') {
        *at += 1;
    }
    let mut node_ = Node { keyword: String::from_utf8_lossy(&text[start..*at]).to_ascii_uppercase(), text: Vec::new(), children: Vec::new() };
    skip(at);
    if node_.keyword.is_empty() || depth > 16 || !matches!(text.get(*at), Some(b'[' | b'(')) {
        return None;
    }
    *at += 1;
    loop {
        skip(at);
        match *text.get(*at)? {
            b']' | b')' => {
                *at += 1;
                return Some(node_);
            }
            b',' => *at += 1,
            b'"' => {
                let from = *at + 1;
                let length = text[from..].iter().position(|byte| *byte == b'"')?;
                node_.text.push(String::from_utf8_lossy(&text[from..from + length]).into_owned());
                *at = from + length + 1;
            }
            _ => {
                let mut probe = *at;
                while text.get(probe).is_some_and(|byte| !matches!(byte, b',' | b']' | b')' | b'[' | b'(')) {
                    probe += 1;
                }
                if matches!(text.get(probe), Some(b'[' | b'(')) {
                    node_.children.push(node(text, at, depth + 1)?);
                } else {
                    node_.text.push(String::from_utf8_lossy(&text[*at..probe]).trim().to_string());
                    *at = probe;
                }
            }
        }
    }
}

fn geographic(datum: &str) -> bool {
    let datum = normal(datum);
    let datum = datum.strip_prefix('d').filter(|rest| rest.starts_with("wgs") || rest.starts_with("etrs")).unwrap_or(&datum);
    ["wgs1984", "wgs84", "worldgeodeticsystem1984", "etrs1989", "etrs89", "europeanterrestrialreferencesystem1989"].iter().any(|known| datum.starts_with(known))
}

fn projected(root: &Node) -> Option<CoordinateSystem> {
    let datum = root.find(&["DATUM", "ENSEMBLE"]).map(Node::name).unwrap_or_default();
    let title = normal(root.name());
    let method = normal(root.find(&["PROJECTION", "METHOD"]).map(Node::name).unwrap_or_default());
    let easting = root.parameter(&["falseeasting", "eastingatprojectioncentre", "eastingatfalseorigin"]);
    let northing = root.parameter(&["falsenorthing", "northingatprojectioncentre", "northingatfalseorigin"]).unwrap_or(0.0);
    let meridian = root.parameter(&["centralmeridian", "longitudeofnaturalorigin", "longitudeoforigin"]);
    let metres = root.child(&["UNIT", "LENGTHUNIT"]).is_none_or(|unit| unit.text.get(1).and_then(|factor| factor.parse::<f64>().ok()) == Some(1.0));
    if !metres {
        return None;
    }
    if normal(datum).contains("ch1903") || normal(datum).contains("swissgrid") {
        return match easting {
            Some(easting) if (easting - 2_600_000.0).abs() < 1.0 => Some(CoordinateSystem::Lv95),
            Some(easting) if (easting - 600_000.0).abs() < 1.0 => Some(CoordinateSystem::Lv03),
            None if title.contains("lv95") => Some(CoordinateSystem::Lv95),
            None if title.contains("lv03") => Some(CoordinateSystem::Lv03),
            _ => None,
        };
    }
    if !geographic(datum) {
        return None;
    }
    if method.contains("mercator") && !method.contains("transverse") {
        let web = method.contains("auxiliarysphere") || method.contains("pseudomercator") || method.contains("popularvisualisation") || title.contains("webmercator") || title.contains("pseudomercator");
        return (web && meridian.unwrap_or(0.0) == 0.0).then_some(CoordinateSystem::WebMercator);
    }
    let zone = (meridian? + 183.0) / 6.0;
    let utm = method.contains("transversemercator") && easting == Some(500_000.0) && root.parameter(&["scalefactor", "scalefactoratnaturalorigin"]) == Some(0.9996) && root.parameter(&["latitudeoforigin", "latitudeofnaturalorigin"]).unwrap_or(0.0) == 0.0;
    (utm && zone.fract() == 0.0 && (1.0..=60.0).contains(&zone) && (northing == 0.0 || northing == 10_000_000.0)).then_some(CoordinateSystem::Utm { zone: zone as u8, south: northing != 0.0 })
}

impl CoordinateSystem {
    /// 🔤️ The system a coordinate system name, URN or URI stands for (`CRS84`, `EPSG:2056`), or that name.
    pub fn from_name(name: &str) -> Result<Self, String> {
        let upper = name.to_ascii_uppercase();
        if upper.ends_with("CRS84") || upper.ends_with("CRS84H") {
            return Ok(Self::Geographic);
        }
        let code = upper.contains("EPSG").then(|| upper.rsplit([':', '/']).next().and_then(|code| code.parse().ok())).flatten();
        code.and_then(Self::from_epsg).ok_or_else(|| name.to_string())
    }

    /// 📜️ The system of a `.prj` text (OGC WKT, ESRI WKT or WKT 2), or the name the file gives it.
    pub fn from_definition(prj: &str) -> Result<CoordinateSystem, String> {
        let bytes = prj.trim_start_matches('\u{feff}').trim().as_bytes();
        let unreadable = || prj.trim().chars().take(60).collect::<String>();
        let mut root = node(bytes, &mut 0, 0).ok_or_else(unreadable)?;
        if root.keyword == "BOUNDCRS" || root.keyword == "COMPD_CS" || root.keyword == "COMPOUNDCRS" {
            let inner = root.find(&["PROJCS", "GEOGCS", "PROJCRS", "GEOGCRS"]).map(|found| found.keyword.clone()).ok_or_else(unreadable)?;
            let at = prj.to_ascii_uppercase().find(&format!("{inner}[")).ok_or_else(unreadable)?;
            root = node(&prj.as_bytes()[at..], &mut 0, 0).ok_or_else(unreadable)?;
        }
        let name = if root.name().is_empty() { unreadable() } else { root.name().to_string() };
        if let Some(known) = root.epsg().and_then(Self::from_epsg) {
            return Ok(known);
        }
        let known = match root.keyword.as_str() {
            "GEOGCS" | "GEOGCRS" | "GEODCRS" => root.find(&["DATUM", "ENSEMBLE"]).filter(|datum| geographic(datum.name())).map(|_| Self::Geographic),
            "PROJCS" | "PROJCRS" => projected(&root),
            _ => None,
        };
        known.ok_or(name)
    }
}
