//! 📚️ EN 1991 example documents.

#![allow(async_fn_in_trait)]


//#region 🪢️Mounts
#[path = "🏢️de-office-compliant/🦀️.rs"]
pub mod de_office_compliant;
#[cfg(test)]
#[path = "🏢️de-office-compliant/🧪️tests/📚️example/🦀️.rs"]
mod example_de_office_compliant;
#[cfg(test)]
#[path = "⚠️multi-fail-noncompliant/🧪️tests/📚️example/🦀️.rs"]
mod example_multi_fail_noncompliant;
#[path = "🧬️subjects/🦀️.rs"]
pub mod example_subjects;
#[cfg(test)]
#[path = "🧬️subjects/🧪️tests/🔬️unit/🦀️.rs"]
mod example_subjects_unit;
#[path = "⚠️multi-fail-noncompliant/🦀️.rs"]
pub mod multi_fail_noncompliant;
#[cfg(test)]
#[path = "🧪️tests/🗜️pack-twins/🦀️.rs"]
mod pack_twins;
//#endregion 🪢️Mounts
