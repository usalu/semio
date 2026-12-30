//! 📋️ The scalar and SI-dimensional property projection of the IFC4 catalogue library.

use super::{IFC_IDENTIFIER_BYTES, IFC_TEXT_BYTES, IfcLibraryError, Part21Builder, ReferenceCursor, V, global_id, input_limit, label, refs};
use semio_s_artifact_norm_iso16757_model::{CatalogueValue, CatalogueUnit, DimensionSignature};
use semio_s_artifact_norm_iso16757_model::part_1::{Product, ProductSeries, PropertyDefinition};
use std::collections::{BTreeMap, BTreeSet};

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct CatalogueProperties {
    definitions: BTreeMap<String, usize>,
    dictionary: Option<u64>,
    references: BTreeMap<String, u64>,
}

impl CatalogueProperties {
    pub(super) fn from_index(definitions: BTreeMap<String, usize>, dictionary: Option<u64>) -> Self {
        Self { definitions, dictionary, references: BTreeMap::new() }
    }

    fn export_one(&mut self, builder: &mut Part21Builder, definitions: &[PropertyDefinition], id: &str, value: &CatalogueValue) -> Result<Option<u64>, IfcLibraryError> {
        let definition = self.definitions.get(id).map(|index| &definitions[*index]);
        let (value, unit) = match definition.and_then(|entry| entry.unit.as_ref()) {
            Some(declared) => {
                let Some((number, measure, unit_type, prefix, unit_name)) = dimensional_si(value, declared, id)? else { return Ok(None) };
                let unit = builder.alloc("IFCSIUNIT", vec![V::Derived, V::Enum(unit_type.into()), prefix.map_or(V::Unset, |value| V::Enum(value.into())), V::Enum(unit_name.into())]);
                (V::Typed { name: measure.into(), items: vec![V::Real(number.into())] }, V::Ref(unit))
            },
            None => {
                let Some(value) = scalar(value, id)? else { return Ok(None) };
                (value, V::Unset)
            },
        };
        if let Some(entry) = definition { input_limit(&entry.names.preferred.text, "property description", IFC_TEXT_BYTES)?; }
        let description = definition.map_or(V::Unset, |entry| V::Str(entry.names.preferred.text.clone()));
        let property = builder.alloc("IFCPROPERTYSINGLEVALUE", vec![label(id)?, description, value, unit]);
        if let Some((identifier, library)) = definition.and_then(|entry| entry.dictionary_property_id.as_deref())
            .filter(|id| dictionary_guid(id)).zip(self.dictionary)
        {
            let reference = *self.references.entry(identifier.into()).or_insert_with(|| builder.alloc("IFCLIBRARYREFERENCE", vec![
                V::Unset, V::Str(identifier.into()), V::Unset, V::Unset, V::Unset, V::Ref(library),
            ]));
            builder.alloc("IFCEXTERNALREFERENCERELATIONSHIP", vec![V::Unset, V::Unset, V::Ref(reference), refs([property])]);
        }
        Ok(Some(property))
    }

}

#[derive(semio_framework_value::RetireOwned)]
enum ValueOrigin { Shared(usize), Explicit(usize) }

#[derive(semio_framework_value::RetireOwned)]
enum PropertyPhase { Shared, Explicit, Emit, References, Complete }

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct ProductPropertyCursor {
    phase: PropertyPhase,
    shared: usize,
    explicit_index: usize,
    values: BTreeMap<String, ValueOrigin>,
    explicit: BTreeSet<String>,
    properties: Vec<u64>,
    references: Option<ReferenceCursor>,
}

pub(super) enum PropertyStep { Progress, Complete(V) }

impl ProductPropertyCursor {
    pub(super) fn new() -> Self {
        Self { phase: PropertyPhase::Shared, shared: 0, explicit_index: 0, values: BTreeMap::new(), explicit: BTreeSet::new(), properties: Vec::new(), references: None }
    }

    pub(super) fn step(&mut self, properties: &mut CatalogueProperties, builder: &mut Part21Builder, catalogue: &str, definitions: &[PropertyDefinition], series: &ProductSeries, product: &Product) -> Result<PropertyStep, IfcLibraryError> {
        loop {
            match self.phase {
                PropertyPhase::Shared => {
                    if let Some((id, _)) = series.shared_property_values.get_index(self.shared) {
                        input_limit(id, "shared property ID", IFC_IDENTIFIER_BYTES)?;
                        self.values.insert(id.clone(), ValueOrigin::Shared(self.shared));
                        self.shared += 1;
                        return Ok(PropertyStep::Progress);
                    }
                    self.phase = PropertyPhase::Explicit;
                }
                PropertyPhase::Explicit => {
                    if let Some(property) = product.static_properties.get(self.explicit_index) {
                        let id = &property.definition_id;
                        input_limit(id, "static property ID", IFC_IDENTIFIER_BYTES)?;
                        if !self.explicit.insert(id.clone()) { return Err(IfcLibraryError::PropertyValue(id.clone())); }
                        if property.function_id.is_none() {
                            self.values.insert(id.clone(), ValueOrigin::Explicit(self.explicit_index));
                        } else {
                            self.values.remove(id);
                        }
                        self.explicit_index += 1;
                        return Ok(PropertyStep::Progress);
                    }
                    self.phase = PropertyPhase::Emit;
                }
                PropertyPhase::Emit => {
                    if let Some((id, origin)) = self.values.pop_first() {
                        let value = match origin {
                            ValueOrigin::Shared(index) => series.shared_property_values.get_index(index).expect("indexed shared property").1,
                            ValueOrigin::Explicit(index) => &product.static_properties[index].value,
                        };
                        if let Some(property) = properties.export_one(builder, definitions, &id, value)? { self.properties.push(property); }
                        return Ok(PropertyStep::Progress);
                    }
                    if self.properties.is_empty() { self.phase = PropertyPhase::Complete; continue; }
                    self.references = Some(ReferenceCursor::new(std::mem::take(&mut self.properties)));
                    self.phase = PropertyPhase::References;
                }
                PropertyPhase::References => {
                    if self.references.as_mut().expect("property references").step() { return Ok(PropertyStep::Progress); }
                    self.phase = PropertyPhase::Complete;
                }
                PropertyPhase::Complete => {
                    let Some(references) = self.references.as_mut() else { return Ok(PropertyStep::Complete(V::Unset)) };
                    let set = builder.alloc("IFCPROPERTYSET", vec![
                        global_id(catalogue, "scalar-properties", &product.id), V::Unset, V::Str("Catalogue properties".into()), V::Unset,
                        references.take_value(),
                    ]);
                    return Ok(PropertyStep::Complete(refs([set])));
                }
            }
        }
    }
}

pub(super) fn dimensional_si(value: &CatalogueValue, declared: &CatalogueUnit, id: &str) -> Result<Option<(f64, &'static str, &'static str, Option<&'static str>, &'static str)>, IfcLibraryError> {
    let refused = || IfcLibraryError::PropertyValue(id.into());
    let (value, unit) = match value {
        CatalogueValue::Decimal { value } => (*value, declared),
        CatalogueValue::Quantity { value, unit } if unit.dimension == declared.dimension => (*value, unit),
        _ => return Ok(None),
    };
    let (measure, unit_type, prefix, unit_name) = match declared.dimension {
        DimensionSignature::LENGTH => ("IFCLENGTHMEASURE", "LENGTHUNIT", None, "METRE"),
        DimensionSignature::LENGTH_2 => ("IFCAREAMEASURE", "AREAUNIT", None, "SQUARE_METRE"),
        DimensionSignature::LENGTH_3 => ("IFCVOLUMEMEASURE", "VOLUMEUNIT", None, "CUBIC_METRE"),
        DimensionSignature::MASS => ("IFCMASSMEASURE", "MASSUNIT", Some("KILO"), "GRAM"),
        DimensionSignature::TIME => ("IFCTIMEMEASURE", "TIMEUNIT", None, "SECOND"),
        DimensionSignature::TEMPERATURE => {
            let scale = match unit.symbol.as_str() {
                "K" if unit.si_factor == 1.0 => "KELVIN",
                "°C" if unit.si_factor == 1.0 => "DEGREE_CELSIUS",
                _ => return Err(refused()),
            };
            ("IFCTHERMODYNAMICTEMPERATUREMEASURE", "THERMODYNAMICTEMPERATUREUNIT", None, scale)
        }
        DimensionSignature::PRESSURE => return Err(refused()),
        _ => return Ok(None),
    };
    if !value.is_finite() || !unit.si_factor.is_finite() || unit.si_factor <= 0.0 { return Err(refused()); }
    let converted = value * unit.si_factor;
    if !converted.is_finite() || (value != 0.0 && converted == 0.0) { return Err(refused()); }
    Ok(Some((converted, measure, unit_type, prefix, unit_name)))
}

/// 🔤️ One scalar value borrowed from the catalogue.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Scalar<'a> { Enumeration(&'static str), Integer(i64), Real(f64), Text(&'a str) }

/// 🏷️ The IFC measure and the borrowed value of one catalogue scalar.
pub(super) fn scalar_of<'a>(value: &'a CatalogueValue, id: &str) -> Result<Option<(&'static str, Scalar<'a>)>, IfcLibraryError> {
    Ok(Some(match value {
        CatalogueValue::Boolean { value } => ("IFCBOOLEAN", Scalar::Enumeration(if *value { "T" } else { "F" })),
        CatalogueValue::Integer { value } => ("IFCINTEGER", Scalar::Integer(*value)),
        CatalogueValue::Decimal { value } if value.is_finite() => ("IFCREAL", Scalar::Real(*value)),
        CatalogueValue::Decimal { .. } => return Err(IfcLibraryError::PropertyValue(id.into())),
        CatalogueValue::Text { value } => { input_limit(value, "property text", IFC_TEXT_BYTES)?; ("IFCTEXT", Scalar::Text(value)) },
        CatalogueValue::Identifier { value } | CatalogueValue::Enumeration { value } |
        CatalogueValue::Controlled { value, .. } if value.len() <= IFC_IDENTIFIER_BYTES && value.chars().count() <= 255 => ("IFCIDENTIFIER", Scalar::Text(value)),
        CatalogueValue::Identifier { .. } | CatalogueValue::Enumeration { .. } |
        CatalogueValue::Controlled { .. } => return Err(IfcLibraryError::PropertyValue(id.into())),
        _ => return Ok(None),
    }))
}

fn scalar(value: &CatalogueValue, id: &str) -> Result<Option<V>, IfcLibraryError> {
    Ok(scalar_of(value, id)?.map(|(name, value)| V::Typed { name: name.into(), items: vec![match value {
        Scalar::Enumeration(value) => V::Enum(value.into()),
        Scalar::Integer(value) => V::Int(value),
        Scalar::Real(value) => V::Real(value.into()),
        Scalar::Text(value) => V::Str(value.into()),
    }] }))
}

pub(super) fn dictionary_guid(value: &str) -> bool {
    value.len() == 36 && value.bytes().enumerate().all(|(i, byte)| match i {
        8 | 13 | 18 | 23 => byte == b'-',
        _ => byte.is_ascii_hexdigit(),
    })
}

#[cfg(test)]
mod length_tests {
    use super::*;

    #[test]
    fn length_measure_cases() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("length-cases.json")).unwrap();
        for case in cases {
            let unit = CatalogueUnit { symbol: "fixture".into(), dimension: match case["dimension"].as_str().unwrap() { "length" => DimensionSignature::LENGTH, "area" => DimensionSignature::LENGTH_2, "volume" => DimensionSignature::LENGTH_3, "mass" => DimensionSignature::MASS, "time" => DimensionSignature::TIME, "pressure" => DimensionSignature::PRESSURE, _ => DimensionSignature::DIMENSIONLESS }, si_factor: case["factor"].as_f64().unwrap() };
            let value = case["value"].as_f64().unwrap();
            let value = if case["quantity"].as_bool().unwrap() { CatalogueValue::Quantity { value, unit: unit.clone() } } else { CatalogueValue::Decimal { value } };
            let result = dimensional_si(&value, &unit, "p").map(|v| v.map(|entry| entry.0));
            if case["error"] == true { assert!(result.is_err(), "{}", case["id"]); } else { assert_eq!(result.unwrap(), case["expected"].as_f64(), "{}", case["id"]); }
        }
        let invalid = CatalogueUnit { symbol: "m".into(), dimension: DimensionSignature::LENGTH, si_factor: 1.0 };
        assert!(dimensional_si(&CatalogueValue::Decimal { value: f64::NAN }, &invalid, "p").is_err());
        let different = CatalogueUnit { dimension: DimensionSignature::LENGTH_2, ..invalid.clone() };
        assert_eq!(dimensional_si(&CatalogueValue::Quantity { value: 1.0, unit: different }, &invalid, "p").unwrap(), None);
        assert!(dimensional_si(&CatalogueValue::Decimal { value: f64::MAX }, &CatalogueUnit { si_factor: 2.0, ..invalid }, "p").is_err());
    }

    #[test]
    fn temperature_scale_cases() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("temperature-cases.json")).unwrap();
        for case in cases {
            let unit = |symbol: &str| CatalogueUnit { symbol: symbol.into(), dimension: DimensionSignature::TEMPERATURE, si_factor: case["factor"].as_f64().unwrap() };
            let number = case["value"].as_f64().unwrap();
            let value = match case["supplied"].as_str() { Some(symbol) => CatalogueValue::Quantity { value: number, unit: unit(symbol) }, None => CatalogueValue::Decimal { value: number } };
            let result = dimensional_si(&value, &unit(case["declared"].as_str().unwrap()), "p");
            match case["expected"].as_str() {
                Some(scale) => assert_eq!(result.unwrap(), Some((number, "IFCTHERMODYNAMICTEMPERATUREMEASURE", "THERMODYNAMICTEMPERATUREUNIT", None, scale)), "{}", case["id"]),
                None => assert!(result.is_err(), "{}", case["id"]),
            }
        }
    }
}
