//! 🔁️ Converts compatible units against the generated, case-sensitive worksheet unit table.

use super::super::{finite, Eval, Val, NA};

#[derive(Clone, Copy)]
struct Unit {
    dimension: &'static str,
    scale: f64,
    origin: f64,
    prefix_power: i32,
}

include!(concat!(env!("OUT_DIR"), "/worksheet_units.rs"));

fn exact(name: &str) -> Option<Unit> {
    UNITS.binary_search_by(|(symbol, _)| symbol.cmp(&name)).ok().map(|index| UNITS[index].1)
}

fn scaled(name: &str) -> Option<Unit> {
    exact(name).or_else(|| {
        PREFIXES.iter().find_map(|&(prefix, scale, binary)| {
            let unit = exact(name.strip_prefix(prefix)?)?;
            if unit.prefix_power == 0 || binary && unit.dimension != "information" {
                return None;
            }
            Some(Unit { scale: unit.scale * scale.powi(unit.prefix_power), ..unit })
        })
    })
}

pub(super) fn convert(number: f64, from: &str, to: &str) -> Eval<Val> {
    let source = scaled(from).ok_or(NA)?;
    let target = scaled(to).ok_or(NA)?;
    if source.dimension != target.dimension {
        return Err(NA);
    }
    let factor = source.scale / target.scale;
    finite((number + source.origin).mul_add(factor, -target.origin))
}
