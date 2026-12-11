extern crate semio_framework_value_derive as value_derive;

#[path = "../🧱️catalogue-core/🦀️.rs"]
pub mod catalogue_core;
#[path = "../📚️part-1-catalogue/🦀️.rs"]
pub mod part_1;
#[path = "../📖️part-4-dictionary/🦀️.rs"]
pub mod part_4;
#[path = "../🔄️part-5-exchange/🦀️.rs"]
pub mod part_5;

pub use catalogue_core::{CatalogueId, CatalogueValue, CatalogueUnit, DimensionSignature, IdMap, NullState};

#[path = "../🛬️native-syntax/🦀️.rs"]
mod native_syntax;

pub fn retire_decoded_catalogue_value(value:CatalogueValue){let mut pending=vec![value];while let Some(value)=pending.pop(){if let CatalogueValue::List{items}=value{pending.extend(items);}}}
