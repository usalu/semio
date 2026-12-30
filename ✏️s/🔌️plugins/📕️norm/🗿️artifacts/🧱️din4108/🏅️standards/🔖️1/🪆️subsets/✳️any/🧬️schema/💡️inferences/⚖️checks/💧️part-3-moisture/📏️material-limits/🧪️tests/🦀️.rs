//! 🧪️ Condensate material limits against the shared neutral fixture.
use semio_s_artifact_norm_din4108_checks::part_3::material_limits::*;

#[test]
fn material_limits_follow_neutral_cases() {
    for line in include_str!("../../../../../../🧪️tests/🧫️fixtures/💧️condensate-materials/🔣️.tsv").lines() {
        let values: Vec<f64> = line.split('\t').map(|value| value.parse().unwrap()).collect();
        let [mass, known, limited, damage_resistance, timber, products, limit, status] = values.try_into().unwrap();
        let materials = (known == 1.0).then_some(CondensateMaterials {
            limited_capillarity: limited == 1.0,
            materials_resist_damage: damage_resistance == 1.0,
            timber_increase_pp: timber,
            wood_product_increase_pp: products,
        });
        let result = condensate_limits(mass, materials, false);
        assert_eq!(result.mass_limit_kg_m2, limit, "{line}");
        assert_eq!(result.complies, (status >= 0.0).then_some(status == 1.0), "{line}");
        assert_eq!(condensate_limits(mass, materials, true).mass_limit_kg_m2, 0.5, "{line}");
    }
}
