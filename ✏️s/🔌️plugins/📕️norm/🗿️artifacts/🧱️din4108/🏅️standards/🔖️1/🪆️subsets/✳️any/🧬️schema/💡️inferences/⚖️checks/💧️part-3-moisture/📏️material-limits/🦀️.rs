//! 💧️ Material-dependent condensate limits for DIN 4108-3:2024-03 §5.2.2 and §5.2.3.

use semio_s_plugin_norm_compliance::ndp_common;

/// 🧾️ Verified material basis at the condensation locations of one envelope element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CondensateMaterials {
    pub limited_capillarity: bool,
    pub materials_resist_damage: bool,
    pub timber_increase_pp: f64,
    pub wood_product_increase_pp: f64,
}

impl CondensateMaterials {
    /// 🪵️ The moisture increase in mass percent that is entered for a catalogue material of wood; `None` for every other material.
    pub fn increase_entered_for(&self, material_id: &str) -> Option<f64> {
        match material_id {
            "timber" | "wood" | "softwood" => Some(self.timber_increase_pp),
            "osb" => Some(self.wood_product_increase_pp),
            _ => None,
        }
    }
}

/// 🪵 Registry row of the largest moisture increase of timber, in mass percent.
pub const TIMBER_INCREASE: &str = "ndp.din4108-3.moisture-increase.timber";
/// 🪚 Registry row of the largest moisture increase of wood products, in mass percent.
pub const WOOD_PRODUCT_INCREASE: &str = "ndp.din4108-3.moisture-increase.wood-products";

/// 📏️ Governing mass limit and whether the condensation and material requirements are established.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CondensateLimits {
    pub mass_limit_kg_m2: f64,
    pub complies: Option<bool>,
}

/// 🧽️ Catalogue materials that do not take up water by capillarity: DIN 4108-3 §5.2.2 names foams, mineral wool and foils.
pub const NON_ABSORBENT_MATERIALS: &[&str] = &["mineral_wool", "glass_wool", "rock_wool", "eps", "eps_w", "xps", "pu", "pir", "pe_foil"];

/// 🧮 Condensate and material verification: the smaller mass limit holds when the condensate touches a non-absorbent layer, whatever the evidence says. Evaporation is assessed separately.
pub fn condensate_limits(mass_kg_m2: f64, materials: Option<CondensateMaterials>, touches_non_absorbent: bool) -> CondensateLimits {
    let materials = materials.filter(|m| [m.timber_increase_pp, m.wood_product_increase_pp]
        .into_iter().all(|value| value.is_finite() && value >= 0.0));
    let limit = if touches_non_absorbent || materials.is_some_and(|m| m.limited_capillarity) { ndp_common("ndp.din4108-3.mass-limit.wood-light") } else { ndp_common("ndp.din4108-3.mass-limit.general") };
    let complies = if !mass_kg_m2.is_finite() || mass_kg_m2 < 0.0 {
        None
    } else if mass_kg_m2 == 0.0 || mass_kg_m2 > limit {
        Some(mass_kg_m2 == 0.0)
    } else {
        materials.map(|m| {
            let (timber, wood_products) = (m.timber_increase_pp <= ndp_common(TIMBER_INCREASE), m.wood_product_increase_pp <= ndp_common(WOOD_PRODUCT_INCREASE));
            m.materials_resist_damage && timber && wood_products
        })
    };
    CondensateLimits { mass_limit_kg_m2: limit, complies }
}
