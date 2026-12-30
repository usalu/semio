//! 🔗️ Dimensions of a shape that are bound to a property. One geometry object serves several variants, so drawing, volume and clearance all use the entered dimension; where a bound property gives another length, both are named.

use super::{GeometryNode, GeometryObject};
use crate::part_1::{Product, ProductSeries, ProductVariant, PropertyDefinition};
use crate::{CatalogueValue, DimensionSignature, Iso16757Snapshot};
use std::collections::{HashMap, HashSet};

/// 🎯️ Relative round-off of a length converted to metres.
const ROUND_OFF: f64 = 1e-9;

/// 🏷️ A variant, or a product without variants, that is drawn with a geometry object.
pub struct GeometryUser<'a> {
    product: &'a Product,
    variant: Option<&'a ProductVariant>,
    series: Option<&'a ProductSeries>,
}

impl<'a> GeometryUser<'a> {
    pub fn name(&self) -> &'a str {
        self.variant.map_or(self.product.id.as_str(), |variant| variant.id.as_str())
    }

    /// 🔎️ The value of a property: of the variant, else of the product, else of the series; a calculated value has none here.
    pub fn value(&self, definition: &str) -> Option<&'a CatalogueValue> {
        let own = self.variant.into_iter().flat_map(|variant| &variant.property_values).chain(&self.product.static_properties).find(|entry| entry.definition_id == definition);
        match own {
            Some(entry) => entry.function_id.is_none().then_some(&entry.value),
            None => self.series.and_then(|series| series.shared_property_values.get(definition)),
        }
    }
}

/// 🗂️ The users of every geometry object; a variant without a geometry of its own has that of its series.
pub fn geometry_users(document: &Iso16757Snapshot) -> HashMap<&str, Vec<GeometryUser<'_>>> {
    let owners: HashMap<&str, &ProductSeries> = document.catalogue.product_series.iter().rev().map(|series| (series.id.as_str(), series)).collect();
    let mut users: HashMap<&str, Vec<GeometryUser<'_>>> = HashMap::new();
    for product in &document.catalogue.products {
        let series = owners.get(product.series_id.as_str()).copied();
        let shared = series.and_then(|series| series.geometry_id.as_deref());
        let variants = product.variants.iter().map(|variant| (variant.geometry_id.as_deref().or(shared), Some(variant)));
        let bare = product.variants.is_empty().then_some((shared, None));
        for (id, variant) in variants.chain(bare) {
            if let Some(id) = id {
                users.entry(id).or_default().push(GeometryUser { product, variant, series });
            }
        }
    }
    users
}

/// 📏️ A property value as a length in metres greater than 0.
pub fn metres(value: &CatalogueValue, definition: &PropertyDefinition) -> Option<f64> {
    let (number, unit) = match value {
        CatalogueValue::Decimal { value } => (*value, definition.unit.as_ref()?),
        CatalogueValue::Integer { value } => (*value as f64, definition.unit.as_ref()?),
        CatalogueValue::Quantity { value, unit } => (*value, unit),
        _ => return None,
    };
    let convertible = unit.dimension == DimensionSignature::LENGTH && unit.si_factor.is_finite() && unit.si_factor > 0.0;
    convertible.then_some(number * unit.si_factor).filter(|length| length.is_finite() && *length > 0.0)
}

/// ↔️ An entered dimension whose bound property gives another length for one user, or no length at all.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundDifference {
    pub object: String,
    pub parameter: String,
    pub property: String,
    pub user: String,
    pub entered: f64,
    pub bound: Option<f64>,
}

fn own_dimensions(shape: &GeometryNode, name: &str) -> Vec<f64> {
    let (mut found, mut pending): (Vec<f64>, _) = (Vec::new(), vec![shape]);
    while let Some(node) = pending.pop() {
        match node {
            GeometryNode::Primitive { parameters, .. } => {
                if let Some(value) = parameters.get(name).filter(|value| !found.contains(value)) {
                    found.push(*value);
                }
            }
            GeometryNode::Transform { child, .. } => pending.push(child),
            GeometryNode::Boolean { children, .. } => pending.extend(children.iter().rev()),
            GeometryNode::Reference { .. } => {}
        }
    }
    found
}

/// ↔️ Every difference between the entered dimensions of one object and the properties they are bound to, each pair of values once.
pub fn bound_differences(document: &Iso16757Snapshot, id: &str, object: &GeometryObject, users: &[GeometryUser<'_>]) -> Vec<BoundDifference> {
    let mut found = Vec::new();
    let Some(shape) = object.shape.as_ref().filter(|_| !users.is_empty()) else { return found };
    for (parameter, property) in object.parameter_bindings.iter() {
        let entered = own_dimensions(shape, parameter);
        let definition = document.catalogue.property_definitions.iter().find(|definition| definition.id == *property);
        let mut seen = HashSet::new();
        for user in users.iter().filter(|_| !entered.is_empty()) {
            let bound = definition.and_then(|definition| metres(user.value(property)?, definition));
            if !seen.insert(bound.map(f64::to_bits)) {
                continue;
            }
            let differs = |value: &&f64| bound.is_none_or(|bound| (bound - **value).abs() > ROUND_OFF * bound);
            found.extend(entered.iter().filter(differs).map(|value| BoundDifference { object: id.to_owned(), parameter: parameter.clone(), property: property.clone(), user: user.name().to_owned(), entered: *value, bound }));
        }
    }
    found
}

/// 🔢️ A length in metres without the round-off of its conversion, to a micrometre where it is larger than that.
fn length(value: f64) -> String {
    let rounded = (value * 1e6).round() / 1e6;
    if rounded == 0.0 || !rounded.is_finite() { value.to_string() } else { rounded.to_string() }
}

/// 🗣️ The sentences that name both values of the first difference, count further ones and state which value counts; nothing without a difference.
pub fn difference_note(differences: &[BoundDifference]) -> Option<(String, String)> {
    let BoundDifference { parameter, property, user, entered, bound, .. } = differences.first()?;
    let (dimension, abmessung) = super::words::dimension(parameter).unwrap_or((parameter.as_str(), parameter.as_str()));
    let german = |value: f64| length(value).replace('.', ",");
    let (gives, ergibt) = bound.map_or_else(|| ("no length".to_owned(), "keine Länge".to_owned()), |bound| (format!("{} m", length(bound)), format!("{} m", german(bound))));
    let (more, weitere) = match differences.len() - 1 {
        0 => Default::default(),
        count => (format!(" Further differences: {count}."), format!(" Weitere Abweichungen: {count}.")),
    };
    Some((
        format!("The dimension '{dimension}' is entered as {} m, but the property '{property}' of '{user}' gives {gives}.{more} Drawing, volume and clearance use the entered dimension.", length(*entered)),
        format!("Das Maß '{abmessung}' ist mit {} m eingegeben, die Eigenschaft '{property}' von '{user}' ergibt aber {ergibt}.{weitere} Zeichnung, Volumen und Freiraum verwenden das eingegebene Maß.", german(*entered)),
    ))
}
