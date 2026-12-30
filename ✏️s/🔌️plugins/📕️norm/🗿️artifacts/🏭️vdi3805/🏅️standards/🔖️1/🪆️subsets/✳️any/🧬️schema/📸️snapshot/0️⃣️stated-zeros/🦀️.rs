//! 0️⃣ The entries of a catalogue where 0 can be a true value, and the statements a document makes about them.

use super::Vdi3805Snapshot;
use semio_framework_value::{DslValue, ToValue};
use semio_s_plugin_norm_compliance::{StatedZero, ZeroPath};

/// 🧭️ Where 0 can be true: a valve without a minimum authority, and a curve point of 0 (the dead band of a valve, no head left at full flow of a pump).
pub const ZERO_PATHS: &[ZeroPath] = &[
    ZeroPath {
        template: "catalog.products[].configuration.attributes.authorityMin",
        member: None,
        used: true,
        hint: ("the data sheet or the manufacturer's statement that the valve needs no minimum authority", "das Datenblatt oder die Herstellerangabe, nach der das Ventil keine Mindestautorität braucht"),
    },
    ZeroPath {
        template: "curves[].points",
        member: Some("y"),
        used: true,
        hint: ("the data sheet or test report that shows the 0 in this curve, such as the dead band of a valve or no head at full flow of a pump", "das Datenblatt oder der Prüfbericht, der die 0 in dieser Kennlinie zeigt, etwa der Totbereich eines Ventils oder keine Förderhöhe bei vollem Förderstrom einer Pumpe"),
    },
];

impl Vdi3805Snapshot {
    /// 0️⃣ The stated zeros of the document, sorted by path.
    pub fn stated(&self) -> &[StatedZero] {
        self.stated_zeros.as_deref().unwrap_or_default()
    }

    /// 🌳️ The entries [`ZERO_PATHS`] names, at their document paths; the native records stay out, because no statement rests on them.
    pub fn zero_entries(&self) -> DslValue {
        self.zero_entries_of(|_| true)
    }

    /// 🔎️ [`Self::zero_entries`] with only the products and curves `named` picks by id.
    pub fn zero_entries_of(&self, named: impl Fn(&str) -> bool) -> DslValue {
        let object = |fields: Vec<(&str, DslValue)>| DslValue::Object(fields.into_iter().map(|(name, value)| (name.to_owned(), value)).collect());
        let products = self.catalog.products.iter().filter(|product| named(&product.id)).map(|product| object(vec![("id", product.id.to_value()), ("configuration", object(vec![("attributes", product.configuration.attributes.to_value())]))])).collect();
        let curves = self.curves.iter().filter(|(id, _)| named(id)).map(|(id, curve)| (id.clone(), object(vec![("points", curve.points.to_value())]))).collect();
        object(vec![("catalog", object(vec![("products", DslValue::Array(products))])), ("curves", DslValue::Object(curves))])
    }
}
