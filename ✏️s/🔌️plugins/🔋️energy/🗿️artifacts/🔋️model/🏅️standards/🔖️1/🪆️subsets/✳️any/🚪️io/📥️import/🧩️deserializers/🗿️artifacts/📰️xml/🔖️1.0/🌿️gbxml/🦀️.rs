//! 📰️ model <- gbXML
//!
//! 🌿️ Reads a Green Building XML document (campus, buildings, spaces, zones, surfaces with adjacency, openings, constructions, layers, materials, window types,
//! schedules and loads) into the energy model in SI units. Every element or value that is skipped, assumed or approximated becomes a localized [`Notice`]
//! naming the element type and name.
//!
//! @see https://www.gbxml.org/schema_doc/7.03/GreenBuildingXML_Ver7.03.html

use crate::air_exchange::InfiltrationMethod;
use crate::epjson::{compose_schedule, enclosed_volume};
use crate::export::epjson::surface_basis;
use crate::export::report::notice;
use crate::model::{
    Construction, EntityId, EquipmentGain, Fenestration, IdealLoadsSystem, Infiltration, LightingGain, Material, Model, OutsideBoundary, PeopleGain, ShadingSurface, Site, Space, Surface, SurfaceClass, SurfaceRoughness, Thermostat, Zone,
};
use crate::schedule::{ConstantSchedule, ScheduleId};
use crate::snapshot::EnergyModelSnapshot;
use semio_framework_diagnostic::{TextError, TextSpan, notice::{Notice, Noticed}};
use semio_framework_value::ValueRefusalKind;
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlDocument, XmlNode};
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::{xml_document_from_bytes_if_root, xml_document_from_text_if_root};
pub use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::is_utf16_xml_document;
use std::collections::{BTreeMap, BTreeSet};

#[path = "📏️units/🦀️.rs"]
mod units;
pub use units::*;

#[path = "📐️geometry/🦀️.rs"]
mod shell;
use shell::{area, dot, newell, points_outward, Point};

#[path = "🧱️assemblies/🦀️.rs"]
mod assemblies;
use assemblies::{Assemblies, Glazing};

#[path = "🗓️schedules/🦀️.rs"]
mod schedules;
use schedules::Schedules;

const ZONE_BASE: u32 = 1;
const MATERIAL_BASE: u32 = 1_000;
const CONSTRUCTION_BASE: u32 = 100_000;
const SURFACE_BASE: u32 = 200_000;
const FENESTRATION_BASE: u32 = 400_000;
const GAIN_BASE: u32 = 600_000;
const HVAC_BASE: u32 = 700_000;
const SPACE_BASE: u32 = 800_000;
const SHADING_BASE: u32 = 900_000;

/// 🫙️ Window optics assumed when the document states none.
const ASSUMED_GLAZING: Glazing = Glazing { u_value_w_m2k: 2.8, shgc: 0.6, vlt: 0.6 };
/// 🧍️ Total heat of a seated person assumed when the document states none, W.
const ASSUMED_PERSON_HEAT_W: f64 = 120.0;

/// 🌳️ One XML element with its element children and character data.
#[derive(Debug, Default)]
pub struct Element {
    name: String,
    attrs: Vec<(String, String)>,
    children: Vec<Element>,
    text: String,
}

impl Element {
    fn of(node: &XmlNode) -> Option<Element> {
        let XmlNode::Element { name, attrs, children } = node else { return None };
        let mut element = Element { name: name.rsplit(':').next().unwrap_or(name).to_string(), attrs: attrs.iter().map(|attr| (attr.name.clone(), attr.value.clone())).collect(), ..Element::default() };
        for child in children {
            match child {
                XmlNode::Text { text } | XmlNode::CData { text } => element.text.push_str(text),
                other => element.children.extend(Element::of(other)),
            }
        }
        Some(element)
    }

    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }

    fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> {
        self.children.iter().filter(move |child| child.name == name)
    }

    fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|child| child.name == name)
    }

    fn text(&self) -> String {
        self.text.trim().to_string()
    }

    fn number(&self) -> Option<f64> {
        self.text.trim().parse::<f64>().ok().filter(|value| value.is_finite())
    }

    /// ➗️ A unitless value as a fraction, from `unit="Percent"` or `Fraction`.
    fn fraction(&self) -> Option<f64> {
        self.number().map(|value| if self.attr("unit") == Some("Percent") { value / 100.0 } else { value })
    }

    /// 🪪️ The `id` and the name a user knows the element by.
    fn identity(&self) -> (String, String) {
        let id = self.attr("id").unwrap_or_default().to_string();
        let name = self.child("Name").map(Element::text).filter(|name| !name.is_empty()).unwrap_or_else(|| id.clone());
        (id, name)
    }
}

/// 🏷️ Names unique per collection and free of the delimiters EnergyPlus files cannot hold.
#[derive(Default)]
pub struct Names {
    taken: BTreeSet<(&'static str, String)>,
    renamed: Vec<(&'static str, String, String)>,
}

impl Names {
    fn unique(&mut self, kind: &'static str, wanted: &str) -> String {
        let cleaned = wanted.replace([',', ';', '!', '\n', '\r', '\t'], " ").trim().to_string();
        let base = if cleaned.is_empty() { kind.to_string() } else { cleaned };
        let mut name = base.clone();
        let mut counter = 1;
        while !self.taken.insert((kind, name.to_lowercase())) {
            counter += 1;
            name = format!("{base} {counter}");
        }
        if name != wanted {
            self.renamed.push((kind, wanted.to_string(), name.clone()));
        }
        name
    }
}

/// 🧰️ What every part of the import shares: the document units, the names taken and the notices.
pub struct Context {
    length_unit: &'static str,
    area_factor: f64,
    volume_factor: f64,
    temperature_unit: String,
    names: Names,
    notices: Vec<Notice>,
}

impl Context {
    fn notice(&mut self, code: &str, kind: &str, name: &str, en: impl Into<String>, de: impl Into<String>) {
        let notice = notice(code, kind, name, en, de);
        if !self.notices.contains(&notice) {
            self.notices.push(notice);
        }
    }

    /// 🔎️ Notices every child element of `element` outside `known`.
    fn audit(&mut self, element: &Element, kind: &str, name: &str, known: &[&str]) {
        let unread: BTreeSet<&str> = element.children.iter().map(|child| child.name.as_str()).filter(|child| !known.contains(child)).collect();
        if !unread.is_empty() {
            let listed = unread.into_iter().collect::<Vec<_>>().join(", ");
            self.notice("gbxml.element.ignored", kind, name, format!("these entries are not carried into the model: {listed}"), format!("diese Einträge werden nicht ins Modell übernommen: {listed}"));
        }
    }

    fn blower_door(&mut self, kind: &str, name: &str) {
        self.notice("gbxml.infiltration.blower-door", kind, name, "its InfiltrationFlow (blower door result) is not carried over and is not converted into an infiltration rate", "sein InfiltrationFlow (Blower-Door-Ergebnis) wird nicht übernommen und nicht in eine Infiltrationsrate umgerechnet");
    }

    /// 📏️ The child `tag` of `element` in SI units, from its own `unit` attribute or `default_unit`.
    fn quantity(&mut self, element: &Element, tag: &str, quantity: Quantity, default_unit: &str, kind: &str, name: &str) -> Option<f64> {
        let child = element.child(tag)?;
        let value = child.number()?;
        let unit = child.attr("unit").unwrap_or(default_unit);
        match factor(quantity, unit) {
            Some(factor) => Some(value * factor),
            None => {
                self.notice("gbxml.unit.unknown", kind, name, format!("{tag} is skipped, its unit \"{unit}\" is not known"), format!("{tag} wird übersprungen, die Einheit \"{unit}\" ist unbekannt"));
                None
            }
        }
    }

    fn temperature(&mut self, element: &Element, tag: &str, kind: &str, name: &str) -> Option<f64> {
        let child = element.child(tag)?;
        let value = child.number()?;
        let unit = child.attr("unit").unwrap_or(&self.temperature_unit).to_string();
        let converted = celsius(value, &unit);
        if converted.is_none() {
            self.notice("gbxml.unit.unknown", kind, name, format!("{tag} is skipped, its unit \"{unit}\" is not known"), format!("{tag} wird übersprungen, die Einheit \"{unit}\" ist unbekannt"));
        }
        converted
    }

    fn glazing(&mut self, element: &Element, kind: &str, name: &str) -> Glazing {
        let u_value = self.quantity(element, "U-value", Quantity::Transmittance, "WPerSquareMeterK", kind, name);
        let shgc = element.children_named("SolarHeatGainCoeff").find(|shgc| shgc.attr("solarIncidentAngle").is_none_or(|angle| angle.parse::<f64>() == Ok(0.0))).and_then(Element::fraction);
        let vlt = element.children_named("Transmittance").find(|transmittance| transmittance.attr("type").is_none_or(|value| value == "Visible")).and_then(Element::fraction);
        if u_value.is_none() || shgc.is_none() || vlt.is_none() {
            self.notice("gbxml.window.optics-assumed", kind, name, "missing U-value, solar heat gain coefficient or visible transmittance are assumed as 2.8 W/m2K, 0.6 and 0.6", "fehlende Werte für U, g oder Lichtdurchlass werden mit 2,8 W/m2K, 0,6 und 0,6 angenommen");
        }
        Glazing { u_value_w_m2k: u_value.unwrap_or(ASSUMED_GLAZING.u_value_w_m2k), shgc: shgc.unwrap_or(ASSUMED_GLAZING.shgc), vlt: vlt.unwrap_or(ASSUMED_GLAZING.vlt) }
    }
}

/// 📐️ The ring of an element's `PlanarGeometry` in metres.
fn ring_of(element: &Element, length: f64) -> Vec<Point> {
    let mut ring: Vec<Point> = element
        .child("PlanarGeometry")
        .and_then(|geometry| geometry.child("PolyLoop"))
        .map(|polyloop| {
            polyloop
                .children_named("CartesianPoint")
                .filter_map(|point| {
                    let mut coordinates = point.children_named("Coordinate").filter_map(Element::number);
                    Some([coordinates.next()? * length, coordinates.next()? * length, coordinates.next()? * length])
                })
                .collect()
        })
        .unwrap_or_default();
    if ring.len() > 3 && ring.first() == ring.last() {
        ring.pop();
    }
    ring
}

struct RawSurface<'a> {
    element: &'a Element,
    name: String,
    kind: String,
    spaces: Vec<String>,
    ring: Vec<Point>,
}

struct RawSpace<'a> {
    element: &'a Element,
    id: String,
    name: String,
    zone: usize,
    faces: Vec<usize>,
}

const GBXML_NAMESPACE: &str = "http://www.gbxml.org/schema";

fn accepts_root(name: &str, attrs: &[XmlAttr]) -> bool {
    if let Some((prefix, local)) = name.split_once(':') {
        return !prefix.is_empty() && local == "gbXML" && attrs.iter().any(|attr|
            attr.name.strip_prefix("xmlns:") == Some(prefix) && attr.value == GBXML_NAMESPACE);
    }
    name == "gbXML" && attrs.iter().find(|attr| attr.name == "xmlns")
        .is_none_or(|attr| attr.value.is_empty() || attr.value == GBXML_NAMESPACE)
}

fn read_root(text: &str) -> Result<Element, GbxmlImportError> {
    let document = xml_document_from_text_if_root(text.trim_start_matches('\u{feff}'), accepts_root)
        .map_err(GbxmlImportError::invalid)?;
    document_root(document)
}

fn document_root(document: Option<XmlDocument>) -> Result<Element, GbxmlImportError> {
    document.and_then(|document| document.root.as_ref().and_then(Element::of)).ok_or(GbxmlImportError::NotGbxml)
}

/// 📥️ Decodes gbXML text into the engine model and the notices of everything it could not carry.
pub fn decode_model(text: &str) -> Result<(Model, Vec<Notice>), String> {
    decode_root(read_root(text).map_err(|error| error.to_string())?)
}

fn decode_root(root: Element) -> Result<(Model, Vec<Notice>), String> {
    let mut context = Context { length_unit: "Meters", area_factor: 1.0, volume_factor: 1.0, temperature_unit: root.attr("temperatureUnit").unwrap_or("C").to_string(), names: Names::default(), notices: Vec::new() };
    let length_unit = root.attr("lengthUnit").unwrap_or("Meters");
    let length = factor(Quantity::Length, length_unit).ok_or_else(|| format!("gbXML: unknown lengthUnit \"{length_unit}\""))?;
    context.length_unit = match length_unit.to_ascii_lowercase().as_str() {
        "feet" => "Feet",
        "inches" => "Inches",
        "millimeters" => "Millimeters",
        "centimeters" => "Centimeters",
        "yards" => "Yards",
        "miles" => "Miles",
        "kilometers" => "Kilometers",
        _ => "Meters",
    };
    let area_unit = root.attr("areaUnit").unwrap_or("SquareMeters");
    context.area_factor = factor(Quantity::Area, area_unit).ok_or_else(|| format!("gbXML: unknown areaUnit \"{area_unit}\""))?;
    let volume_unit = root.attr("volumeUnit").unwrap_or("CubicMeters");
    context.volume_factor = factor(Quantity::Volume, volume_unit).ok_or_else(|| format!("gbXML: unknown volumeUnit \"{volume_unit}\""))?;
    context.audit(&root, "gbXML", "document", &["Campus", "Zone", "Construction", "Layer", "Material", "WindowType", "Schedule", "WeekSchedule", "DaySchedule", "DocumentHistory"]);

    let campus = root.child("Campus").ok_or("gbXML: there is no Campus")?;
    let (_, campus_name) = campus.identity();
    context.audit(campus, "Campus", &campus_name, &["Name", "Description", "Location", "Building", "Surface"]);
    let mut model = Model { version: "25.2".to_string(), ..Model::default() };
    model.name = campus.children_named("Building").next().map(|building| building.identity().1).filter(|name| !name.is_empty()).unwrap_or_else(|| campus_name.clone());
    model.site = site(campus, &campus_name, &mut context);

    let mut assemblies = Assemblies::read(&root, &mut context, &mut model);
    let mut schedules = Schedules::read(&root, &mut context, &mut model);

    let mut zones: Vec<(Option<&Element>, String)> = Vec::new();
    let mut zone_ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut spaces: Vec<RawSpace> = Vec::new();
    for building in campus.children_named("Building") {
        let (_, building_name) = building.identity();
        if building.child("InfiltrationFlow").is_some() {
            context.blower_door("Building", &building_name);
        }
        context.audit(building, "Building", &building_name, &["Name", "Description", "Area", "Space", "BuildingStorey", "StreetAddress", "InfiltrationFlow"]);
        for element in building.children_named("Space") {
            let (id, name) = element.identity();
            context.audit(element, "Space", &name, &["Name", "Description", "Area", "Volume", "PeopleNumber", "PeopleHeatGain", "LightPowerPerArea", "EquipPowerPerArea", "AirChangesPerHour", "InfiltrationFlow", "ShellGeometry", "SpaceBoundary", "CADObjectId"]);
            let zone = match element.attr("zoneIdRef").and_then(|reference| root.children_named("Zone").find(|zone| zone.attr("id") == Some(reference)).map(|zone| (reference, zone))) {
                Some((reference, zone)) => *zone_ids.entry(reference.to_string()).or_insert_with(|| {
                    zones.push((Some(zone), zone.identity().1));
                    zones.len() - 1
                }),
                None => {
                    context.notice("gbxml.space.zone-assumed", "Space", &name, "names no zone and gets its own", "nennt keine Zone und erhält eine eigene");
                    zones.push((None, name.clone()));
                    zones.len() - 1
                }
            };
            spaces.push(RawSpace { element, id, name, zone, faces: Vec::new() });
        }
    }
    if spaces.is_empty() {
        return Err("gbXML: there is no Space".to_string());
    }
    for element in root.children_named("Zone") {
        let (id, name) = element.identity();
        if !zone_ids.contains_key(&id) {
            context.notice("gbxml.zone.empty", "Zone", &name, "skipped, no space belongs to it", "übersprungen, kein Raum gehört dazu");
        }
    }

    let mut surfaces: Vec<RawSurface> = Vec::new();
    for element in campus.children_named("Surface") {
        let (_, name) = element.identity();
        context.audit(element, "Surface", &name, &["Name", "Description", "AdjacentSpaceId", "RectangularGeometry", "PlanarGeometry", "Opening", "CADObjectId"]);
        let kind = element.attr("surfaceType").unwrap_or_default().to_string();
        let ring = ring_of(element, length);
        if ring.len() < 3 || area(&ring) < 1e-6 {
            context.notice("gbxml.surface.no-geometry", "Surface", &name, "skipped, it has no planar polygon with an area", "übersprungen, es hat kein ebenes Vieleck mit Fläche");
            continue;
        }
        let mut adjacent = Vec::new();
        for reference in element.children_named("AdjacentSpaceId").filter_map(|space| space.attr("spaceIdRef")) {
            match spaces.iter().position(|space| space.id == reference) {
                Some(space) => adjacent.push(spaces[space].id.clone()),
                None => context.notice("gbxml.surface.unknown-space", "Surface", &name, format!("the adjacent space \"{reference}\" is not defined"), format!("der angrenzende Raum \"{reference}\" ist nicht definiert")),
            }
        }
        let index = surfaces.len();
        for reference in &adjacent {
            if let Some(space) = spaces.iter_mut().find(|space| &space.id == reference) {
                if !space.faces.contains(&index) {
                    space.faces.push(index);
                }
            }
        }
        surfaces.push(RawSurface { element, name, kind, spaces: adjacent, ring });
    }

    for index in 0..surfaces.len() {
        if surfaces[index].kind == "Shade" {
            continue;
        }
        let Some(space) = surfaces[index].spaces.first().and_then(|first| spaces.iter().find(|space| &space.id == first)) else { continue };
        let shell: Vec<&[Point]> = space.faces.iter().map(|face| surfaces[*face].ring.as_slice()).collect();
        let Some(face) = space.faces.iter().position(|face| *face == index) else { continue };
        if points_outward(&shell, face) == Some(false) {
            surfaces[index].ring.reverse();
        }
    }

    let mut zone_names = Vec::new();
    for (index, (_, wanted)) in zones.iter().enumerate() {
        let name = context.names.unique("Zone", wanted);
        zone_names.push(name.clone());
        model.zones.push(Zone { id: EntityId(ZONE_BASE + index as u32), name, volume_m3: 0.0, multiplier: 1, conditioned: false, part_of_total_floor_area: true });
    }

    for raw in &surfaces {
        decode_surface(raw, &spaces, &mut assemblies, &mut context, &mut model, length);
    }

    let volumes = decode_spaces(&spaces, &surfaces, &mut context, &mut model);
    decode_loads(&spaces, &mut schedules, &mut context, &mut model);
    decode_air_changes(&spaces, &volumes, &mut schedules, &mut context, &mut model);
    decode_conditioning(&zones, &spaces, &mut schedules, &mut context, &mut model);

    for (kind, wanted, given) in std::mem::take(&mut context.names.renamed) {
        context.notice("gbxml.name.changed", kind, &wanted, format!("is renamed to \"{given}\" because names must be unique and without , ; !"), format!("wird in \"{given}\" umbenannt, weil Namen eindeutig und ohne , ; ! sein müssen"));
    }
    Ok((model, context.notices))
}

fn site(campus: &Element, campus_name: &str, context: &mut Context) -> Site {
    let location = campus.child("Location");
    let read = |tag: &str| location.and_then(|location| location.child(tag)).and_then(Element::number);
    let (latitude, longitude) = (read("Latitude"), read("Longitude"));
    if latitude.is_none() || longitude.is_none() {
        context.notice("gbxml.site.location-missing", "Campus", campus_name, "states no latitude and longitude; 0 is used until a weather file or the site is set", "nennt keine Breite und Länge; es gilt 0, bis Wetterdatei oder Standort gesetzt sind");
    }
    let elevation = location.and_then(|location| context.quantity(location, "Elevation", Quantity::Length, context.length_unit, "Campus", campus_name));
    let time_zone_hours = (longitude.unwrap_or(0.0) / 15.0).round();
    context.notice("gbxml.site.time-zone-assumed", "Campus", campus_name, format!("gbXML states no time zone; UTC{time_zone_hours:+} from the longitude is assumed"), format!("gbXML nennt keine Zeitzone; UTC{time_zone_hours:+} wird aus der Länge angenommen"));
    Site { latitude_deg: latitude.unwrap_or(0.0), longitude_deg: longitude.unwrap_or(0.0), elevation_m: elevation.unwrap_or(0.0), time_zone_hours, north_axis_deg: read("CADModelAzimuth").unwrap_or(0.0) }
}

/// 🧱️ One gbXML surface as a shading surface, a boundary surface, or a pair of surfaces between two spaces.
fn decode_surface(raw: &RawSurface, spaces: &[RawSpace], assemblies: &mut Assemblies, context: &mut Context, model: &mut Model, length: f64) {
    if raw.kind == "Shade" {
        let id = EntityId(SHADING_BASE + model.shading_surfaces.len() as u32);
        let name = context.names.unique("Shade", &raw.name);
        model.shading_surfaces.push(ShadingSurface { id, name, vertices_m: raw.ring.clone(), transmittance_schedule_id: None });
        if raw.element.child("Opening").is_some() {
            context.notice("gbxml.opening.skipped", "Surface", &raw.name, "the openings of a shade are not kept", "Öffnungen eines Schattenkörpers werden nicht übernommen");
        }
        return;
    }
    let zone_of = |id: &String| spaces.iter().find(|space| &space.id == id).map(|space| EntityId(ZONE_BASE + space.zone as u32));
    let Some(zone) = raw.spaces.first().and_then(zone_of) else {
        context.notice("gbxml.surface.no-space", "Surface", &raw.name, "skipped, it is adjacent to no space", "übersprungen, es grenzt an keinen Raum");
        return;
    };
    let interior = matches!(raw.kind.as_str(), "InteriorWall" | "InteriorFloor" | "Ceiling" | "Air");
    let partner = raw.spaces.get(1).filter(|second| Some(*second) != raw.spaces.first()).and_then(zone_of);
    let normal = newell(&raw.ring);
    let length_of_normal = dot(normal, normal).sqrt();
    let upward = normal[2] / length_of_normal;
    let horizontal = |up: f64| if up < 0.0 { SurfaceClass::Floor } else { SurfaceClass::Ceiling };
    let (mut class, mut boundary, mut sun, mut wind) = match raw.kind.as_str() {
        "ExteriorWall" => (SurfaceClass::ExteriorWall, OutsideBoundary::OutdoorAir, true, true),
        "Roof" => (SurfaceClass::Roof, OutsideBoundary::OutdoorAir, true, true),
        "ExposedFloor" | "RaisedFloor" => (SurfaceClass::Floor, OutsideBoundary::OutdoorAir, false, true),
        "UndergroundWall" => (SurfaceClass::ExteriorWall, OutsideBoundary::Ground, false, false),
        "UndergroundSlab" | "SlabOnGrade" => (SurfaceClass::Floor, OutsideBoundary::Ground, false, false),
        "UndergroundCeiling" => (SurfaceClass::Ceiling, OutsideBoundary::Ground, false, false),
        "InteriorWall" | "Air" if upward.abs() < 0.707 => (SurfaceClass::InteriorWall, OutsideBoundary::Adiabatic, false, false),
        "InteriorFloor" | "Ceiling" | "Air" => (horizontal(upward), OutsideBoundary::Adiabatic, false, false),
        "InteriorWall" => (SurfaceClass::InteriorWall, OutsideBoundary::Adiabatic, false, false),
        other => {
            context.notice("gbxml.surface.type-assumed", "Surface", &raw.name, format!("the surface type \"{other}\" is read as an exterior wall"), format!("die Flächenart \"{other}\" wird als Außenwand gelesen"));
            (SurfaceClass::ExteriorWall, OutsideBoundary::OutdoorAir, true, true)
        }
    };
    if raw.element.attr("exposedToSun") == Some("false") {
        sun = false;
    }
    if !interior && partner.is_some() {
        context.notice("gbxml.surface.exterior-between-spaces", "Surface", &raw.name, "is marked exterior but lies between two spaces; it is read as interior", "ist als außen markiert, liegt aber zwischen zwei Räumen; es wird als innen gelesen");
        (sun, wind) = (false, false);
    }
    if partner.is_some() {
        class = match class {
            SurfaceClass::ExteriorWall | SurfaceClass::InteriorWall => SurfaceClass::Interzone,
            SurfaceClass::Roof => SurfaceClass::Ceiling,
            other => other,
        };
    } else if interior {
        context.notice("gbxml.surface.one-sided", "Surface", &raw.name, "interior surface with one space; it is read as adiabatic", "Innenfläche mit einem Raum; sie wird als adiabat gelesen");
    }
    let construction = if raw.kind == "Air" && raw.element.attr("constructionIdRef").is_none() {
        context.notice("gbxml.surface.air-boundary", "Surface", &raw.name, "an air boundary is read as a surface with almost no thermal resistance", "eine Luftgrenze wird als Fläche fast ohne Wärmewiderstand gelesen");
        assemblies.air_boundary(context, model)
    } else {
        let kind = match raw.kind.as_str() {
            "Roof" => "roof",
            "InteriorWall" => "partition",
            "InteriorFloor" | "Ceiling" => "interior floor",
            "UndergroundSlab" | "SlabOnGrade" | "ExposedFloor" | "RaisedFloor" => "floor",
            _ => "wall",
        };
        assemblies.construction(context, model, raw.element.attr("constructionIdRef"), kind, &raw.name)
    };

    let id = EntityId(SURFACE_BASE + model.surfaces.len() as u32);
    let name = context.names.unique("Surface", &raw.name);
    if let Some(partner_zone) = partner {
        let partner_id = EntityId(id.0 + 1);
        let partner_name = context.names.unique("Surface", &format!("{name} (other side)"));
        boundary = OutsideBoundary::Interzone(partner_id);
        model.surfaces.push(Surface { id, name, zone_id: zone, class, vertices_m: raw.ring.clone(), construction_id: construction, outside_boundary_condition: boundary, sun_exposed: sun, wind_exposed: wind, multiplier: 1 });
        let mirrored = assemblies.mirrored(context, model, construction);
        let partner_class = match class {
            SurfaceClass::Floor => SurfaceClass::Ceiling,
            SurfaceClass::Ceiling => SurfaceClass::Floor,
            other => other,
        };
        model.surfaces.push(Surface { id: partner_id, name: partner_name, zone_id: partner_zone, class: partner_class, vertices_m: raw.ring.iter().rev().copied().collect(), construction_id: mirrored, outside_boundary_condition: OutsideBoundary::Interzone(id), sun_exposed: false, wind_exposed: false, multiplier: 1 });
        if raw.element.child("Opening").is_some() {
            context.notice("gbxml.opening.interior-skipped", "Surface", &raw.name, "openings between two spaces are not kept", "Öffnungen zwischen zwei Räumen werden nicht übernommen");
        }
        return;
    }
    model.surfaces.push(Surface { id, name, zone_id: zone, class, vertices_m: raw.ring.clone(), construction_id: construction, outside_boundary_condition: boundary, sun_exposed: sun, wind_exposed: wind, multiplier: 1 });
    for opening in raw.element.children_named("Opening") {
        decode_opening(opening, raw, id, assemblies, context, model, length);
    }
}

fn decode_opening(element: &Element, host: &RawSurface, surface_id: EntityId, assemblies: &mut Assemblies, context: &mut Context, model: &mut Model, length: f64) {
    let (_, wanted) = element.identity();
    context.audit(element, "Opening", &wanted, &["Name", "Description", "RectangularGeometry", "PlanarGeometry", "U-value", "SolarHeatGainCoeff", "Transmittance", "CADObjectId"]);
    let kind = element.attr("openingType").unwrap_or("FixedWindow");
    let window_type = element.attr("windowTypeIdRef").and_then(|id| assemblies.window_types.get(id).copied());
    let glazed = match kind {
        "FixedWindow" | "OperableWindow" | "FixedSkylight" | "OperableSkylight" => true,
        "SlidingDoor" => window_type.is_some(),
        _ => false,
    };
    if !glazed {
        context.notice("gbxml.opening.skipped", "Opening", &wanted, format!("skipped, an opening of type \"{kind}\" has no counterpart; the surface stays closed"), format!("übersprungen, für eine Öffnung vom Typ \"{kind}\" gibt es keine Entsprechung; die Fläche bleibt geschlossen"));
        return;
    }
    let mut ring = ring_of(element, length);
    if ring.len() < 3 || area(&ring) < 1e-6 {
        context.notice("gbxml.opening.no-geometry", "Opening", &wanted, "skipped, it has no planar polygon with an area", "übersprungen, es hat kein ebenes Vieleck mit Fläche");
        return;
    }
    let host_normal = newell(&host.ring);
    if dot(newell(&ring), host_normal) < 0.0 {
        ring.reverse();
    }
    let glazing = window_type.unwrap_or_else(|| match element.attr("constructionIdRef").and_then(|id| assemblies.construction_u.get(id)) {
        Some(u_value) if element.child("U-value").is_none() => {
            context.notice("gbxml.window.optics-assumed", "Opening", &wanted, "takes the U-value of its construction; solar heat gain coefficient and visible transmittance 0.6 are assumed", "übernimmt den U-Wert seines Aufbaus; g-Wert und Lichtdurchlass 0,6 werden angenommen");
            Glazing { u_value_w_m2k: *u_value, ..ASSUMED_GLAZING }
        }
        _ => context.glazing(element, "Opening", &wanted),
    });
    let magnitude = dot(host_normal, host_normal).sqrt();
    let (side, up) = surface_basis([host_normal[0] / magnitude, host_normal[1] / magnitude, host_normal[2] / magnitude]);
    let extent = |points: &[Point], axis: Point| points.iter().map(|point| dot(*point, axis)).fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(value), high.max(value)));
    let (bottom, top) = extent(&ring, up);
    let surface_area = area(&ring);
    if ring.len() > 4 {
        let (left, right) = extent(&ring, side);
        let height = top - bottom;
        let width = surface_area / height.max(1e-6);
        let anchor = ring[0];
        let at = |across: f64, along: f64| {
            let (a, b) = (across - dot(anchor, side), along - dot(anchor, up));
            [anchor[0] + side[0] * a + up[0] * b, anchor[1] + side[1] * a + up[1] * b, anchor[2] + side[2] * a + up[2] * b]
        };
        let middle = (left + right) / 2.0;
        let mut rectangle = vec![at(middle - width / 2.0, bottom), at(middle + width / 2.0, bottom), at(middle + width / 2.0, top), at(middle - width / 2.0, top)];
        if dot(newell(&rectangle), host_normal) < 0.0 {
            rectangle.reverse();
        }
        context.notice("gbxml.opening.rectangle", "Opening", &wanted, format!("its {} corners are replaced by a rectangle of the same height and area", ring.len()), format!("seine {} Ecken werden durch ein Rechteck gleicher Höhe und Fläche ersetzt", ring.len()));
        ring = rectangle;
    }
    let (base, _) = extent(&host.ring, up);
    let id = EntityId(FENESTRATION_BASE + model.fenestrations.len() as u32);
    let name = context.names.unique("Opening", &wanted);
    model.fenestrations.push(Fenestration {
        id,
        name,
        surface_id,
        u_value_w_m2k: glazing.u_value_w_m2k,
        shgc: glazing.shgc,
        vlt: glazing.vlt,
        area_m2: surface_area,
        height_m: top - bottom,
        sill_height_m: (bottom - base).max(0.0),
        frame_conductance_w_k: 0.0,
        divider_conductance_w_k: 0.0,
        overhang_depth_m: 0.0,
        overhang_offset_m: 0.0,
        fin_depth_m: 0.0,
        fin_offset_m: 0.0,
        glazing_construction_id: None,
        vertices_m: ring,
    });
}

fn floor_of(model: &Model, zone: EntityId) -> f64 {
    model.surfaces.iter().filter(|surface| surface.zone_id == zone && surface.class == SurfaceClass::Floor).map(|surface| area(&surface.vertices_m)).sum()
}

fn space_area(space: &RawSpace, surfaces: &[RawSurface], context: &mut Context) -> f64 {
    if let Some(stated) = context.quantity(space.element, "Area", Quantity::Area, "SquareMeters", "Space", &space.name) {
        return if space.element.child("Area").is_some_and(|area| area.attr("unit").is_some()) { stated } else { stated * context.area_factor };
    }
    space
        .faces
        .iter()
        .map(|face| &surfaces[*face])
        .filter(|surface| {
            let normal = newell(&surface.ring);
            let outward = if surface.spaces.first() == Some(&space.id) { normal[2] } else { -normal[2] };
            surface.kind != "Shade" && outward < -0.707 * dot(normal, normal).sqrt()
        })
        .map(|surface| area(&surface.ring))
        .sum()
}

fn decode_spaces(spaces: &[RawSpace], surfaces: &[RawSurface], context: &mut Context, model: &mut Model) -> Vec<f64> {
    let mut volumes = Vec::with_capacity(spaces.len());
    for (index, space) in spaces.iter().enumerate() {
        let floor = space_area(space, surfaces, context);
        let volume = match context.quantity(space.element, "Volume", Quantity::Volume, "CubicMeters", "Space", &space.name) {
            Some(stated) => {
                if space.element.child("Volume").is_some_and(|volume| volume.attr("unit").is_some()) {
                    stated
                } else {
                    stated * context.volume_factor
                }
            }
            None => {
                let rings: Vec<Vec<Point>> = space
                    .faces
                    .iter()
                    .map(|face| &surfaces[*face])
                    .filter(|surface| surface.kind != "Shade")
                    .map(|surface| if surface.spaces.first() == Some(&space.id) { surface.ring.clone() } else { surface.ring.iter().rev().copied().collect() })
                    .collect();
                let volume = enclosed_volume(rings.iter().map(Vec::as_slice));
                context.notice("gbxml.space.volume-derived", "Space", &space.name, format!("states no volume; {volume:.3} m3 is computed from its surfaces"), format!("nennt kein Volumen; {volume:.3} m3 werden aus den Flächen berechnet"));
                volume
            }
        };
        volumes.push(volume);
        let zone_id = EntityId(ZONE_BASE + space.zone as u32);
        if let Some(zone) = model.zones.get_mut(space.zone) {
            zone.volume_m3 += volume;
        }
        let name = context.names.unique("Space", &space.name);
        model.spaces.push(Space { id: EntityId(SPACE_BASE + index as u32), name, zone_id, floor_area_m2: floor });
    }
    volumes
}

/// 💨️ `Space/AirChangesPerHour` as one infiltration per zone, the mean of the spaces that state it weighted by their volume. A zone without any stated value gets no infiltration rather than 0.
fn decode_air_changes(spaces: &[RawSpace], volumes: &[f64], schedules: &mut Schedules, context: &mut Context, model: &mut Model) {
    for index in 0..model.zones.len() {
        let name = model.zones[index].name.clone();
        let mut stated: Vec<(f64, f64, bool)> = Vec::new();
        let mut silent: Vec<&str> = Vec::new();
        for (space, volume) in spaces.iter().zip(volumes).filter(|(space, _)| space.zone == index) {
            if space.element.child("InfiltrationFlow").is_some() {
                context.blower_door("Space", &space.name);
            }
            match space.element.child("AirChangesPerHour").and_then(Element::number).filter(|rate| *rate >= 0.0) {
                Some(rate) => stated.push((rate, *volume, space.element.child("Volume").is_some())),
                None => silent.push(&space.name),
            }
        }
        if stated.is_empty() {
            context.notice("gbxml.infiltration.unset", "Zone", &name, "states no air change rate, so no infiltration is set", "nennt keine Luftwechselrate, deshalb ist keine Infiltration gesetzt");
            continue;
        }
        let weighted = stated.iter().all(|(_, volume, _)| *volume > 0.0);
        let rate = if weighted { stated.iter().map(|(rate, volume, _)| rate * volume).sum::<f64>() / stated.iter().map(|(_, volume, _)| volume).sum::<f64>() } else { stated.iter().map(|(rate, ..)| rate).sum::<f64>() / stated.len() as f64 };
        if stated.len() > 1 && stated.iter().any(|(.., has_volume)| !has_volume) {
            let how = if weighted { ("weighted by volumes computed from the geometry", "mit aus der Geometrie berechneten Volumen gewichtet") } else { ("the plain mean of the spaces", "der einfache Mittelwert der Räume") };
            context.notice("gbxml.infiltration.volume-missing", "Zone", &name, format!("a space states no volume; the air change rate is {}", how.0), format!("ein Raum nennt kein Volumen; die Luftwechselrate ist {}", how.1));
        }
        if !silent.is_empty() {
            let listed = silent.join(", ");
            context.notice("gbxml.infiltration.partly-stated", "Zone", &name, format!("{listed} state no air change rate; the zone takes the rate of its other spaces"), format!("{listed} nennen keine Luftwechselrate; die Zone übernimmt die Rate ihrer anderen Räume"));
        }
        context.notice("gbxml.infiltration.assumed-natural", "Zone", &name, format!("AirChangesPerHour = {rate:.3} is read as infiltration under natural conditions; gbXML does not say whether it means infiltration or ventilation"), format!("AirChangesPerHour = {rate:.3} wird als Infiltration unter natürlichen Bedingungen gelesen; gbXML sagt nicht, ob Infiltration oder Lüftung gemeint ist"));
        let schedule_id = schedules.constant(model, 1.0);
        model.infiltrations.push(Infiltration {
            id: EntityId(GAIN_BASE + index as u32),
            zone_id: EntityId(ZONE_BASE + index as u32),
            schedule_id,
            method: InfiltrationMethod::ScheduledAch,
            design_flow_ach: rate,
            flow_per_exterior_area_m3_s_m2: 0.0,
            effective_leakage_area_m2: 0.0,
            discharge_coefficient: 1.0,
            stack_height_m: 0.0,
            constant_term_coefficient: 1.0,
            temperature_term_coefficient: 0.0,
            velocity_term_coefficient: 0.0,
            velocity_squared_term_coefficient: 0.0,
        });
    }
}

/// 💡️ Lights, equipment and people of every space, spread over the floor of its zone.
fn decode_loads(spaces: &[RawSpace], schedules: &mut Schedules, context: &mut Context, model: &mut Model) {
    let mut next = GAIN_BASE;
    let mut id = || {
        next += 1;
        EntityId(next)
    };
    for (index, space) in spaces.iter().enumerate() {
        let element = space.element;
        let zone_id = EntityId(ZONE_BASE + space.zone as u32);
        let space_floor = model.spaces.get(index).map_or(0.0, |space| space.floor_area_m2);
        let zone_floor = Some(floor_of(model, zone_id)).filter(|floor| *floor > 0.0).unwrap_or_else(|| model.spaces.iter().filter(|space| space.zone_id == zone_id).map(|space| space.floor_area_m2).sum());
        if zone_floor <= 0.0 {
            if element.child("LightPowerPerArea").is_some() || element.child("EquipPowerPerArea").is_some() || element.child("PeopleNumber").is_some() {
                context.notice("gbxml.space.loads-without-floor", "Space", &space.name, "its loads are skipped, neither a floor surface nor an area gives a floor", "seine Lasten werden übersprungen, weder Bodenfläche noch Flächenangabe ergeben einen Boden");
            }
            continue;
        }
        let share = space_floor / zone_floor;
        if let Some(power) = context.quantity(element, "LightPowerPerArea", Quantity::PowerPerArea, "WattPerSquareMeter", "Space", &space.name).filter(|power| *power > 0.0) {
            let schedule_id = schedule_of(element, "lightScheduleIdRef", "lights", space, schedules, context, model);
            model.lighting.push(LightingGain { id: id(), zone_id, schedule_id, watts_per_area: power * share, radiant_fraction: 0.4, visible_fraction: 0.2, return_air_fraction: 0.0 });
            context.notice("gbxml.load.fractions-assumed", "Space", &space.name, "radiant and visible fractions of the loads are assumed", "Strahlungs- und sichtbare Anteile der Lasten werden angenommen");
        }
        if let Some(power) = context.quantity(element, "EquipPowerPerArea", Quantity::PowerPerArea, "WattPerSquareMeter", "Space", &space.name).filter(|power| *power > 0.0) {
            let schedule_id = schedule_of(element, "equipmentScheduleIdRef", "equipment", space, schedules, context, model);
            model.equipment.push(EquipmentGain { id: id(), zone_id, schedule_id, watts_per_area: power * share, radiant_fraction: 0.3, latent_fraction: 0.0 });
            context.notice("gbxml.load.fractions-assumed", "Space", &space.name, "radiant and visible fractions of the loads are assumed", "Strahlungs- und sichtbare Anteile der Lasten werden angenommen");
        }
        if let Some(count) = people_count(element, space_floor, space, context).filter(|count| *count > 0.0) {
            let schedule_id = schedule_of(element, "peopleScheduleIdRef", "people", space, schedules, context, model);
            let (total, sensible_fraction) = person_heat(element, space, context);
            let activity_schedule_id = schedules.constant(model, total);
            model.people.push(PeopleGain { id: id(), zone_id, schedule_id, activity_schedule_id, people_per_area: count / zone_floor, sensible_fraction, latent_fraction: 1.0 - sensible_fraction, radiant_fraction: 0.3 });
        }
    }
}

fn schedule_of(element: &Element, attribute: &str, load: &str, space: &RawSpace, schedules: &mut Schedules, context: &mut Context, model: &mut Model) -> ScheduleId {
    if let Some(found) = element.attr(attribute).and_then(|id| schedules.find(id)) {
        return found;
    }
    let german = match load {
        "lights" => "Beleuchtung",
        "equipment" => "Geräte",
        _ => "Personen",
    };
    context.notice("gbxml.load.schedule-assumed", "Space", &space.name, format!("{load}: no usable schedule, the load is always on"), format!("{german}: kein verwendbarer Zeitplan, die Last ist immer aktiv"));
    schedules.constant(model, 1.0)
}

fn people_count(element: &Element, floor: f64, space: &RawSpace, context: &mut Context) -> Option<f64> {
    let people = element.child("PeopleNumber")?;
    let value = people.number()?;
    match people.attr("unit").unwrap_or("NumberOfPeople") {
        "NumberOfPeople" => Some(value),
        "SquareMPerPerson" => (value > 0.0).then(|| floor / value),
        "SquareFtPerPerson" => (value > 0.0).then(|| floor / (value * 0.092_903_04)),
        other => {
            context.notice("gbxml.unit.unknown", "Space", &space.name, format!("PeopleNumber is skipped, its unit \"{other}\" is not known"), format!("PeopleNumber wird übersprungen, die Einheit \"{other}\" ist unbekannt"));
            None
        }
    }
}

/// 🔥️ Total heat per person in W and its sensible share.
fn person_heat(element: &Element, space: &RawSpace, context: &mut Context) -> (f64, f64) {
    let stated = |kind: &str| {
        element.children_named("PeopleHeatGain").find(|gain| gain.attr("heatGainType") == Some(kind)).and_then(|gain| {
            let factor = if gain.attr("unit") == Some("BtuPerHourPerson") { 0.293_071_070_2 } else { 1.0 };
            gain.number().map(|value| value * factor)
        })
    };
    match (stated("Sensible"), stated("Latent"), stated("Total")) {
        (Some(sensible), Some(latent), _) if sensible + latent > 0.0 => (sensible + latent, sensible / (sensible + latent)),
        (Some(sensible), None, Some(total)) if total > 0.0 => (total, (sensible / total).min(1.0)),
        (_, _, total) => {
            let total = total.unwrap_or(ASSUMED_PERSON_HEAT_W);
            context.notice("gbxml.load.person-heat-assumed", "Space", &space.name, format!("heat per person is taken as {total:.1} W with 60 % sensible"), format!("je Person werden {total:.1} W mit 60 % sensiblem Anteil angesetzt"));
            (total, 0.6)
        }
    }
}

/// 🌡️ Thermostats, ideal loads systems and outdoor air of the conditioned zones.
fn decode_conditioning(zones: &[(Option<&Element>, String)], spaces: &[RawSpace], schedules: &mut Schedules, context: &mut Context, model: &mut Model) {
    for (index, (element, _)) in zones.iter().enumerate() {
        let zone_id = EntityId(ZONE_BASE + index as u32);
        let name = model.zones[index].name.clone();
        if let Some(element) = element {
            context.audit(element, "Zone", &name, &["Name", "Description", "DesignHeatT", "DesignCoolT", "OAFlowPerArea", "OAFlowPerPerson", "CADObjectId"]);
        }
        let condition: BTreeSet<&str> = spaces.iter().filter(|space| space.zone == index).filter_map(|space| space.element.attr("conditionType")).collect();
        let heating = element.and_then(|element| context.temperature(element, "DesignHeatT", "Zone", &name));
        let cooling = element.and_then(|element| context.temperature(element, "DesignCoolT", "Zone", &name));
        let scheduled = |attribute: &str| element.and_then(|element| element.attr(attribute)).and_then(|id| schedules.find(id));
        let (heat_schedule, cool_schedule) = (scheduled("heatSchedIdRef"), scheduled("coolSchedIdRef"));
        const SERVED: [&str; 3] = ["Heated", "Cooled", "HeatedAndCooled"];
        if condition.iter().any(|kind| matches!(*kind, "Vented" | "NaturallyVentedOnly")) {
            context.notice("gbxml.zone.ventilated-only", "Zone", &name, "vented and naturally ventilated spaces are not heated or cooled; their ventilation is not carried over", "belüftete und natürlich belüftete Räume werden weder beheizt noch gekühlt; ihre Lüftung wird nicht übernommen");
        }
        let stated = condition.iter().find(|kind| SERVED.contains(*kind));
        let conditioned = match stated {
            Some(_) => true,
            None => condition.is_empty() && (heating.is_some() || cooling.is_some() || heat_schedule.is_some() || cool_schedule.is_some()),
        };
        if !conditioned {
            continue;
        }
        let (heats, cools) = match condition.iter().filter(|kind| SERVED.contains(*kind)).copied().collect::<Vec<_>>().as_slice() {
            ["Heated"] => (true, false),
            ["Cooled"] => (false, true),
            _ => (true, true),
        };
        let mut setpoint = |context: &mut Context, model: &mut Model, schedule: Option<ScheduleId>, design: Option<f64>, active: bool, assumed: f64, idle: f64, en: &str, de: &str| match (active, schedule, design) {
            (false, _, _) => schedules.constant(model, idle),
            (true, Some(schedule), _) => schedule,
            (true, None, Some(design)) => schedules.constant(model, design),
            (true, None, None) => {
                context.notice("gbxml.zone.setpoint-assumed", "Zone", &name, format!("states no {en} setpoint; {assumed} °C is assumed"), format!("nennt keinen {de}sollwert; {assumed} °C werden angenommen"));
                schedules.constant(model, assumed)
            }
        };
        let heating_setpoint_schedule_id = setpoint(context, model, heat_schedule, heating, heats, 20.0, -50.0, "heating", "Heiz");
        let cooling_setpoint_schedule_id = setpoint(context, model, cool_schedule, cooling, cools, 26.0, 100.0, "cooling", "Kühl");
        let id = EntityId(HVAC_BASE + index as u32);
        model.thermostats.push(Thermostat { id, zone_id, heating_setpoint_schedule_id, cooling_setpoint_schedule_id, heating_throttle_range_k: 0.0, cooling_throttle_range_k: 0.0 });
        let per_person = element.and_then(|element| context.quantity(element, "OAFlowPerPerson", Quantity::Flow, "LPerSec", "Zone", &name)).unwrap_or(0.0);
        let per_area = element.and_then(|element| context.quantity(element, "OAFlowPerArea", Quantity::FlowPerArea, "LPerSecPerSquareM", "Zone", &name)).unwrap_or(0.0);
        model.ideal_loads.push(IdealLoadsSystem {
            id,
            zone_id,
            max_heating_supply_air_temp_c: 50.0,
            min_cooling_supply_air_temp_c: 13.0,
            max_heating_capacity_w: (!heats).then_some(0.0),
            max_cooling_capacity_w: (!cools).then_some(0.0),
            outdoor_air_per_person_m3_s: per_person,
            outdoor_air_per_area_m3_s_m2: per_area,
        });
        model.zones[index].conditioned = true;
    }
}

/// 🛂️ Distinguishes a foreign root from an invalid gbXML document.
#[derive(Debug)]
pub enum GbxmlImportError {
    NotGbxml,
    Invalid(TextError),
}

impl GbxmlImportError {
    fn invalid(message: String) -> Self {
        Self::Invalid(TextError::new(ValueRefusalKind::InvalidValue, message, TextSpan::at(1, 1)))
    }
}

impl std::fmt::Display for GbxmlImportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotGbxml => formatter.write_str("gbXML: the root element is not gbXML"),
            Self::Invalid(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for GbxmlImportError {}

fn model_from_bytes(bytes: &[u8]) -> Result<(Model, Vec<Notice>), GbxmlImportError> {
    let document = xml_document_from_bytes_if_root(bytes, accepts_root).map_err(GbxmlImportError::invalid)?;
    decode_root(document_root(document)?).map_err(GbxmlImportError::invalid)
}

/// 📦️ The gbXML snapshot and every element skipped or approximated.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<Noticed<EnergyModelSnapshot>, GbxmlImportError> {
    let (model, notices) = model_from_bytes(bytes)?;
    let value = EnergyModelSnapshot::from_model(&model).map_err(|error| GbxmlImportError::invalid(format!("gbXML: {error}")))?;
    Ok(Noticed { value, notices })
}

/// 🌉️ gbXML text in, `(model json, notices json)` out, for adapters that cannot name [`Model`].
pub fn model_json_from_gbxml(text: &str) -> Result<(String, String), String> {
    let (model, notices) = decode_model(text)?;
    let notices = semio_framework_pack_json::Value::Array(notices.iter().map(crate::export::report::to_json).collect());
    Ok((semio_framework_pack_json::to_json_string(&model), semio_framework_pack_json::to_string(&notices)))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
