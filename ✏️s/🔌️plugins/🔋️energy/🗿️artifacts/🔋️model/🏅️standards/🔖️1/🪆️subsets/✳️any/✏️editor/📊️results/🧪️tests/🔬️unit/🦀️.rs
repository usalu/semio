use super::*;
use crate::editor_config::{result_field, EnergyModelConfig};

type Row = (u32, f64, f64, f64, f64);

fn summary(id: u32, loss: f64, gain: f64, transmitted: f64, absorbed: f64) -> Row {
    (id, loss, gain, transmitted, absorbed)
}

fn map_of(rows: impl IntoIterator<Item = Row>) -> SurfaceEnergyMap {
    SurfaceEnergyMap(rows.into_iter().map(|(id, loss, gain, transmitted, absorbed)| (id, SurfaceEnergy { conduction_loss_kwh: loss, conduction_gain_kwh: gain, solar_transmitted_kwh: transmitted, solar_absorbed_kwh: absorbed })).collect())
}

#[test]
fn the_colour_ramp_puts_the_extremes_on_its_own_end_stops() {
    let rows = [summary(1, 0.0, 0.0, 0.0, 0.0), summary(2, 200.0, 0.0, 0.0, 0.0), summary(3, 400.0, 0.0, 0.0, 0.0)];
    let map = map_of(rows);
    let (colors, min, max) = surface_colors(&map, ResultField::ConductionLoss);
    assert_eq!((min, max), (0.0, 400.0));
    assert_eq!(colors.len(), 3);
    assert_eq!(colors[&1], hex_to_rgb01(SURFACE_ENERGY_BANDS[0]), "the least loss takes the coldest band");
    assert_eq!(colors[&3], hex_to_rgb01(SURFACE_ENERGY_BANDS[7]), "the greatest loss takes the hottest band");
    assert_ne!(colors[&2], colors[&1], "a middle value does not collapse onto an end stop");
    assert_eq!(band_color(-5.0, 0.0, 400.0), SURFACE_ENERGY_BANDS[0], "below the range clamps to the first band");
    assert_eq!(band_color(9_999.0, 0.0, 400.0), SURFACE_ENERGY_BANDS[7], "above the range clamps to the last band");
}

#[test]
fn an_empty_map_colours_nothing_and_a_flat_map_still_colours() {
    let (colors, min, max) = surface_colors(&SurfaceEnergyMap::default(), ResultField::ConductionLoss);
    assert!(colors.is_empty());
    assert_eq!((min, max), (0.0, 0.0));
    let flat = map_of([summary(1, 5.0, 0.0, 0.0, 0.0), summary(2, 5.0, 0.0, 0.0, 0.0)]);
    let (colors, min, max) = surface_colors(&flat, ResultField::ConductionLoss);
    assert_eq!(colors.len(), 2, "a genuinely uniform, non-zero result is still a result");
    assert_eq!((min, max), (5.0, 5.0));
    assert_eq!(colors[&1], colors[&2]);
}

#[test]
fn a_field_that_is_zero_everywhere_colours_nothing_rather_than_faking_a_flat_result() {
    let empty = map_of([summary(1, 0.0, 3.02, 0.0, 38.7), summary(2, 0.0, 6.06, 0.0, 25.1)]);
    let (colors, min, max) = surface_colors(&empty, ResultField::ConductionLoss);
    assert!(colors.is_empty(), "an all-zero field must not paint anything");
    assert_eq!((min, max), (0.0, 0.0), "and the caption still prints the honest range");
    let (colors, ..) = surface_colors(&empty, ResultField::ConductionGain);
    assert_eq!(colors.len(), 2, "the field that DOES carry the run's conduction still colours");
}

#[test]
fn every_field_reads_its_own_column_and_its_own_wire_id() {
    let map = map_of([summary(9, 1.0, 2.0, 3.0, 4.0)]);
    let energy = *map.get(9).expect("row 9");
    for (field, expected, id) in [
        (ResultField::ConductionLoss, 1.0, "conductionLoss"),
        (ResultField::ConductionGain, 2.0, "conductionGain"),
        (ResultField::SolarTransmitted, 3.0, "solarTransmitted"),
        (ResultField::SolarAbsorbed, 4.0, "solarAbsorbed"),
    ] {
        assert_eq!(energy.field(field), expected, "{id}");
        assert_eq!(field.id(), id);
        assert_eq!(ResultField::from_id(id), Some(field));
    }
    assert_eq!(ResultField::from_id("nope"), None);
    assert_eq!(ResultField::default(), ResultField::ConductionLoss);
}

#[test]
fn the_config_selects_the_field_and_an_unknown_string_falls_back_to_the_default() {
    assert_eq!(result_field(&EnergyModelConfig::default()), ResultField::ConductionLoss);
    let mut cfg = EnergyModelConfig::default();
    cfg.result_field = "solarTransmitted".into();
    assert_eq!(result_field(&cfg), ResultField::SolarTransmitted);
    cfg.result_field = "not-a-field".into();
    assert_eq!(result_field(&cfg), ResultField::ConductionLoss);
}

#[test]
fn the_legend_names_the_field_and_its_range() {
    assert_eq!(legend_caption(ResultField::ConductionLoss, 0.0, 412.34), "Conduction loss · 0.0 – 412.3 kWh");
    assert_eq!(legend_caption(ResultField::SolarTransmitted, 1.25, 9.0), "Solar transmitted · 1.2 – 9.0 kWh");
}

#[test]
fn one_dominant_face_no_longer_collapses_every_other_face_onto_the_coldest_band() {
    let rows = [summary(1, 8.0, 0.0, 0.0, 0.0), summary(2, 11.0, 0.0, 0.0, 0.0), summary(3, 13.0, 0.0, 0.0, 0.0), summary(4, 15.0, 0.0, 0.0, 0.0), summary(5, 300.0, 0.0, 0.0, 0.0)];
    let linear: Vec<&str> = rows.iter().map(|row| band_color(row.1, 8.0, 300.0)).collect();
    assert_eq!(linear.iter().collect::<std::collections::BTreeSet<_>>().len(), 2, "the linear ramp really does collapse this case — the premise of the rank ramp");

    let map = map_of(rows);
    let (colors, min, max) = surface_colors(&map, ResultField::ConductionLoss);
    assert_eq!((min, max), (8.0, 300.0), "the caption still reports the true magnitudes");
    let distinct: std::collections::BTreeSet<[u64; 3]> = colors.values().map(|rgb| rgb.map(f64::to_bits)).collect();
    assert_eq!(distinct.len(), 5, "five distinct values must take five distinct bands, got {colors:?}");
    assert_eq!(colors[&1], hex_to_rgb01(SURFACE_ENERGY_BANDS[0]), "the least loss is still the coldest band");
    assert_eq!(colors[&5], hex_to_rgb01(SURFACE_ENERGY_BANDS[7]), "the greatest loss is still the hottest band");
}

#[test]
fn the_rank_ramp_stays_monotonic_and_ties_share_a_band() {
    let rows = [summary(1, 1.0, 0.0, 0.0, 0.0), summary(2, 2.0, 0.0, 0.0, 0.0), summary(3, 2.0, 0.0, 0.0, 0.0), summary(4, 900.0, 0.0, 0.0, 0.0)];
    let map = map_of(rows);
    let (colors, ..) = surface_colors(&map, ResultField::ConductionLoss);
    assert_eq!(colors[&2], colors[&3], "equal values share a band");
    assert_ne!(colors[&1], colors[&2]);
    assert_ne!(colors[&2], colors[&4]);
    let index = |id: u32| SURFACE_ENERGY_BANDS.iter().position(|hex| hex_to_rgb01(hex) == colors[&id]).expect("every colour is a ramp stop");
    assert!(index(1) < index(2) && index(2) < index(4), "more loss is always warmer");
    assert_eq!((index(1), index(4)), (0, 7));
}

#[test]
fn more_surfaces_than_bands_still_span_the_whole_ramp_monotonically() {
    let rows: Vec<_> = (0..40u32).map(|id| summary(id, f64::from(id) * f64::from(id), 0.0, 0.0, 0.0)).collect();
    let map = map_of(rows);
    let (colors, min, max) = surface_colors(&map, ResultField::ConductionLoss);
    assert_eq!((min, max), (0.0, 1521.0));
    let index = |id: u32| SURFACE_ENERGY_BANDS.iter().position(|hex| hex_to_rgb01(hex) == colors[&id]).expect("every colour is a ramp stop");
    assert_eq!((index(0), index(39)), (0, 7), "the extremes keep the end stops");
    assert_eq!((0..40).map(index).collect::<std::collections::BTreeSet<_>>().len(), 8, "40 surfaces use all eight bands");
    assert!((0..39).all(|id| index(id) <= index(id + 1)), "the ramp never runs backwards");
}

#[test]
fn uneven_values_follow_the_ranked_legend_fixture() {
    let values = [0.0, 1.0, 1.0, 4.0, 100.0];
    let expected = [0, 2, 2, 5, 7];
    let map = map_of(values.into_iter().enumerate().map(|(index, value)| summary(index as u32, value, 0.0, 0.0, 0.0)));
    let (colors, minimum, maximum) = surface_colors(&map, ResultField::ConductionLoss);
    assert_eq!((minimum, maximum), (0.0, 100.0));
    for (index, band) in expected.into_iter().enumerate() {
        assert_eq!(colors[&(index as u32)], hex_to_rgb01(SURFACE_ENERGY_BANDS[band]));
    }
}
