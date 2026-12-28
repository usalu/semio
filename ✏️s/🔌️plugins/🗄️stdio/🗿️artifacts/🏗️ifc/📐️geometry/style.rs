//! 🎨️ Indexed resolution of unambiguous directly styled IFC items.
use super::graph::{GeometryEntity, GeometryStandard, GeometryValue};
use std::collections::HashMap;

#[derive(Clone, Copy)]
enum Target { Missing, Unique(u64), Ambiguous }

/// 🪪️ A copied direct-style match does not borrow the projector or expose its roster.
#[derive(Clone, Copy)]
pub struct DirectStyleMatch(Target);
impl DirectStyleMatch {
    pub fn is_present(self) -> bool { !matches!(self.0, Target::Missing) }
}

/// 🗂️ A production-owned roster populated during the projector's authenticated graph traversal.
#[derive(Default)]
pub struct DirectStyleIndex { targets: HashMap<u64, Target> }
impl DirectStyleIndex {
    pub fn new() -> Self { Self::default() }
    /// 📋️ Records one original row after its ID has been admitted by the caller.
    pub fn observe<V: GeometryValue>(&mut self, row: GeometryEntity<'_, V>) {
        if row.name != "IFCSTYLEDITEM" { return; }
        if let Some(target) = row.args.first().and_then(V::as_reference) {
            self.targets.entry(target).and_modify(|entry| *entry = Target::Ambiguous).or_insert(Target::Unique(row.id));
        }
    }
    pub fn is_empty(&self) -> bool { self.targets.is_empty() }
    pub fn lookup(&self, item: u64) -> DirectStyleMatch { DirectStyleMatch(self.targets.get(&item).copied().unwrap_or(Target::Missing)) }
}

fn entity<'a, V: GeometryValue + 'a>(id: u64, lookup: &mut impl FnMut(u64) -> Result<GeometryEntity<'a, V>, String>) -> Result<GeometryEntity<'a, V>, String> {
    let row = lookup(id)?;
    if row.id != id || row.constituent_count != 1 { return Err("style-complex-or-mismatched-instance".into()); }
    Ok(row)
}

/// 🎯️ Resolve one copied direct match through the caller's exact, metered ID lookup.
pub fn resolve_direct<'a, V: GeometryValue + 'a>(matched: DirectStyleMatch, standard: GeometryStandard, lookup: &mut impl FnMut(u64) -> Result<GeometryEntity<'a, V>, String>) -> Result<Option<[f64; 4]>, String> {
    let styled_id = match matched.0 { Target::Missing => return Ok(None), Target::Ambiguous => return Err("style-ambiguous-item".into()), Target::Unique(id) => id };
    let styled = entity(styled_id, lookup)?;
    if styled.name != "IFCSTYLEDITEM" { return Err("style-mismatched-item".into()); }
    let mut style = entity(single_reference(styled.args.get(1))?, lookup)?;
    if style.name == "IFCPRESENTATIONSTYLEASSIGNMENT" {
        style = entity(single_reference(style.args.first())?, lookup)?;
    }
    if style.name != "IFCSURFACESTYLE" || style.args.get(1).and_then(V::as_enum) != Some("BOTH") { return Err("style-unsupported-surface".into()); }
    let surface = entity(single_reference(style.args.get(2))?, lookup)?;
    if !matches!(surface.name, "IFCSURFACESTYLESHADING" | "IFCSURFACESTYLERENDERING") { return Err("style-unsupported-shading".into()); }
    let colour = entity(surface.args.first().and_then(V::as_reference).ok_or("style-colour-reference")?, lookup)?;
    if colour.name != "IFCCOLOURRGB" { return Err("style-unsupported-colour".into()); }
    let transparency = match surface.args.get(1) {
        None if standard == GeometryStandard::Ifc2x3 && surface.name == "IFCSURFACESTYLESHADING" => 0.,
        Some(value) if value.is_unset() => 0.,
        Some(_) => channel(surface, 1)?,
        None => return Err("style-missing-transparency".into()),
    };
    Ok(Some([channel(colour, 1)?, channel(colour, 2)?, channel(colour, 3)?, 1. - transparency]))
}

fn single_reference<V: GeometryValue>(value: Option<&V>) -> Result<u64, String> {
    let rows = value.and_then(V::as_aggregate).ok_or("style-reference-list")?;
    if rows.len() != 1 { return Err("style-ambiguous-assignment".into()); }
    rows[0].as_reference().ok_or_else(|| "style-reference".into())
}

fn channel<V: GeometryValue>(row: GeometryEntity<'_, V>, index: usize) -> Result<f64, String> {
    row.args.get(index).and_then(V::as_real).filter(|v| v.is_finite() && (0. ..=1.).contains(v)).ok_or_else(|| "style-invalid-component".into())
}

#[cfg(test)]
#[path = "style-tests.rs"]
mod tests;
