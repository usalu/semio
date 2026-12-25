//! 📐️ The base quantities of an IFC file checked against the take-off of the model imported from it. A model stores no derived quantity, so nothing is written into it: every `Qto_*` value the export
//! writes for an element is compared with the computed measure of that element and a difference beyond [`TOLERANCE`] becomes a [`Mismatch`]. Sets of parts (stair and ramp flights, roof layers), of wall
//! sweeps and of storeys (their height is an authored field the import reads) are not compared.
//! 📎 https://standards.buildingsmart.org/IFC/RELEASE/IFC4/ADD2_TC1/HTML/schema/ifcquantityresource/lexical/ifcphysicalquantity.htm

use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::quantities::ElementQuantity;
use semio_s_artifact_stdio_contract::part21::{Part21Document, Part21Instance, Part21Value};
use std::collections::BTreeMap;

/// 📏️ The difference a value may have, as a part of the computed value and never less than the same number of metres, square metres or cubic metres.
pub const TOLERANCE: f64 = 1e-3;

/// ⚖️ One quantity of the file that differs from the computed one.
#[derive(Clone, Debug, PartialEq)]
pub struct Mismatch {
    pub element: String,
    pub set: String,
    pub quantity: String,
    pub file: f64,
    pub computed: f64,
}

impl Mismatch {
    /// 🗣️ The mismatch as a sentence in English (`en`) or German (`de`); `None` for another language.
    pub fn message(&self, language: &str) -> Option<String> {
        let Self { element, set, quantity, file, computed } = self;
        match language {
            "en" => Some(format!("quantity {set}.{quantity} of {element}: the file says {file:.3}, the model gives {computed:.3}")),
            "de" => Some(format!("Menge {set}.{quantity} von {element}: die Datei nennt {file:.3}, das Modell ergibt {computed:.3}")),
            _ => None,
        }
    }
}

/// 🧮️ The computed measure that the export writes as `quantity` of `set`.
pub fn computed(set: &str, quantity: &str, row: &ElementQuantity) -> Option<f64> {
    Some(match (set, quantity) {
        ("Qto_WallBaseQuantities", "Length") => row.length,
        ("Qto_WallBaseQuantities", "Width") => row.width,
        ("Qto_WallBaseQuantities", "Height") => row.height,
        ("Qto_WallBaseQuantities", "GrossFootprintArea") => row.gross_area,
        ("Qto_WallBaseQuantities", "GrossSideArea") => row.gross_side_area,
        ("Qto_WallBaseQuantities", "NetSideArea") => row.net_side_area,
        ("Qto_WallBaseQuantities", "GrossVolume") => row.gross_volume,
        ("Qto_WallBaseQuantities", "NetVolume") => row.net_volume,
        ("Qto_SlabBaseQuantities" | "Qto_CoveringBaseQuantities", "Width") => row.width,
        ("Qto_SlabBaseQuantities", "Perimeter") => row.perimeter,
        ("Qto_SlabBaseQuantities" | "Qto_CoveringBaseQuantities", "GrossArea") => row.gross_area,
        ("Qto_SlabBaseQuantities" | "Qto_CoveringBaseQuantities", "NetArea") => row.net_area,
        ("Qto_SlabBaseQuantities", "GrossVolume") => row.gross_volume,
        ("Qto_SlabBaseQuantities", "NetVolume") => row.net_volume,
        ("Qto_RoofBaseQuantities", "ProjectedArea") => row.gross_area,
        ("Qto_ColumnBaseQuantities" | "Qto_BeamBaseQuantities", "Length") => row.length,
        ("Qto_ColumnBaseQuantities" | "Qto_BeamBaseQuantities", "CrossSectionArea") => row.gross_area,
        ("Qto_ColumnBaseQuantities" | "Qto_BeamBaseQuantities", "GrossVolume") => row.gross_volume,
        ("Qto_ColumnBaseQuantities" | "Qto_BeamBaseQuantities", "NetVolume") => row.net_volume,
        ("Qto_WindowBaseQuantities" | "Qto_DoorBaseQuantities", "Height") => row.height,
        ("Qto_WindowBaseQuantities" | "Qto_DoorBaseQuantities", "Width") => row.width,
        ("Qto_WindowBaseQuantities" | "Qto_DoorBaseQuantities", "Area") => row.gross_area,
        ("Qto_SpaceBaseQuantities", "Height") => row.height,
        ("Qto_SpaceBaseQuantities", "GrossFloorArea") => row.gross_area,
        ("Qto_SpaceBaseQuantities", "NetFloorArea") => row.net_area,
        ("Qto_SpaceBaseQuantities", "GrossVolume") => row.gross_volume,
        ("Qto_SpaceBaseQuantities", "GrossPerimeter") => row.perimeter,
        ("Qto_SpaceBaseQuantities", "GrossWallArea") => row.perimeter * row.height,
        ("Qto_CurtainWallQuantities", "Length") => row.length,
        ("Qto_CurtainWallQuantities", "Height") => row.height,
        ("Qto_CurtainWallQuantities", "GrossSideArea") => row.gross_side_area,
        ("Qto_RampBaseQuantities", "Length") => row.length,
        ("Qto_RampBaseQuantities", "Width") => row.width,
        ("Qto_RampBaseQuantities", "Height") => row.height.abs(),
        ("Qto_RampBaseQuantities", "GrossArea") => row.gross_area,
        ("Qto_RampBaseQuantities", "GrossVolume") => row.gross_volume,
        ("Qto_RailingBaseQuantities", "Length") => row.length,
        ("Qto_RailingBaseQuantities", "Height") => row.height,
        ("Qto_ComponentBaseQuantities", "GrossVolume") => row.gross_volume,
        ("Qto_ComponentBaseQuantities", "GrossFootprintArea") => row.gross_area,
        ("Qto_DuctSegmentBaseQuantities" | "Qto_PipeSegmentBaseQuantities" | "Qto_CableCarrierSegmentBaseQuantities", "Length") => row.length,
        ("Qto_DuctSegmentBaseQuantities" | "Qto_PipeSegmentBaseQuantities" | "Qto_CableCarrierSegmentBaseQuantities", "CrossSectionArea") => row.gross_area,
        ("Qto_DuctSegmentBaseQuantities" | "Qto_PipeSegmentBaseQuantities" | "Qto_CableCarrierSegmentBaseQuantities", "GrossVolume") => row.gross_volume,
        _ => return None,
    })
}

/// 🔍️ The element quantity sets of a document, ready to be compared element by element so a caller can hand the turn back in between.
pub struct Check<'a> {
    by_id: BTreeMap<u64, &'a Part21Instance>,
    definitions: BTreeMap<u64, Vec<u64>>,
}

fn refs(value: Option<&Part21Value>) -> impl Iterator<Item = u64> + '_ {
    value.and_then(Part21Value::as_list).unwrap_or_default().iter().filter_map(Part21Value::as_ref_id)
}

impl<'a> Check<'a> {
    /// 🌱️ Indexes the property and quantity relationships of `document`.
    pub fn new(document: &'a Part21Document) -> Self {
        let mut check = Self { by_id: BTreeMap::new(), definitions: BTreeMap::new() };
        for instance in &document.instances {
            check.by_id.insert(instance.id, instance);
            let Some((name, args)) = instance.primary() else { continue };
            if name.eq_ignore_ascii_case("IFCRELDEFINESBYPROPERTIES") {
                if let Some(set) = args.get(5).and_then(Part21Value::as_ref_id) {
                    refs(args.get(4)).for_each(|object| check.definitions.entry(object).or_default().push(set));
                }
            }
        }
        check
    }

    fn args(&self, id: u64) -> Option<(&'a str, &'a [Part21Value])> {
        self.by_id.get(&id).and_then(|instance| instance.primary()).map(|(name, args)| (name, args.as_slice()))
    }

    /// ⚖️ The mismatches of the instance `ifc`, imported as `element`, against its computed row.
    pub fn element(&self, ifc: u64, element: &str, row: &ElementQuantity) -> Vec<Mismatch> {
        let mut found = Vec::new();
        for (entity, set) in self.definitions.get(&ifc).into_iter().flatten().filter_map(|id| self.args(*id)) {
            if !entity.eq_ignore_ascii_case("IFCELEMENTQUANTITY") {
                continue;
            }
            let set_name = set.get(2).and_then(Part21Value::as_str).unwrap_or_default();
            for (kind, args) in refs(set.get(5)).filter_map(|id| self.args(id)) {
                if !["IFCQUANTITYLENGTH", "IFCQUANTITYAREA", "IFCQUANTITYVOLUME"].iter().any(|entity| kind.eq_ignore_ascii_case(entity)) {
                    continue;
                }
                let (Some(quantity), Some(file)) = (args.first().and_then(Part21Value::as_str), args.get(3).and_then(Part21Value::as_real)) else { continue };
                let Some(computed) = computed(set_name, quantity, row) else { continue };
                if (file - computed).abs() > TOLERANCE * computed.abs().max(1.0) {
                    found.push(Mismatch { element: element.to_string(), set: set_name.to_string(), quantity: quantity.to_string(), file, computed });
                }
            }
        }
        found
    }

    /// ⚖️ The mismatches of every imported instance of `ids` that has a computed row.
    pub fn all(&self, ids: &BTreeMap<u64, String>, rows: &BTreeMap<String, ElementQuantity>) -> Vec<Mismatch> {
        ids.iter().filter_map(|(ifc, id)| rows.get(id).map(|row| self.element(*ifc, id, row))).flatten().collect()
    }
}
