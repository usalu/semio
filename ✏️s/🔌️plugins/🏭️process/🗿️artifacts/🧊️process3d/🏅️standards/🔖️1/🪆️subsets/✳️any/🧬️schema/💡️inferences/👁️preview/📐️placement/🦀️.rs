//! 📐️ The per-machine placement planners the editor runs at the pointer, over the same replay cursor and target piece.

use crate::ValidationContext;
use semio_s_artifact_process_process3d_model::snapshot::{piece_producer, process3d_append_input, process_working_scene_from_snapshot, Capability, CatalogText, Process3dSnapshot, ProcessMeasure};

/// ✅️ A placement a planner accepts: its own rule context and the volume it removes, where the planner states them.
#[derive(Default)]
pub(super) struct Planned {
    pub context: Option<ValidationContext>,
    pub removed_volume: Option<f64>,
}

/// ⛔️ A placement the machine's planner refuses.
pub(super) struct Refused {
    pub rule_id: &'static str,
    pub message: CatalogText,
}

fn pair(inputs: &[String]) -> Option<[&str; 2]> {
    match inputs {
        [first, second] if first != second => Some([first.as_str(), second.as_str()]),
        _ => None,
    }
}

/// 🔍️ Plans `measure` at `position` with the planner of its machine, after `resolved_up_to` steps and never before the step that produced the target piece; `None` for a measure without a planner.
pub(super) fn planned_placement(snapshot: &Process3dSnapshot, capability: &Capability, measure: &ProcessMeasure, position: [f64; 3], inputs: &[String], resolved_up_to: Option<usize>) -> Option<Result<Planned, Refused>> {
    let append = process3d_append_input(snapshot);
    let input = inputs.first().map_or(append.as_str(), String::as_str);
    let scene = process_working_scene_from_snapshot(snapshot);
    let producer = piece_producer(input).and_then(|(id, _)| scene.steps.iter().position(|step| step.id == id)).map_or(0, |index| index + 1);
    let cursor = resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
    let ((rule_id, english, german), planned) = match measure {
        ProcessMeasure::ToolChange { .. } => (
            ("probe-contact", "The probe cannot contact this face or the changer cannot reach it.", "Die Tastkugel kann diese Fläche nicht berühren oder der Wechsler erreicht sie nicht."),
            crate::validate_tool_change_at(&scene, cursor, input, measure).ok().map(|_| Planned::default()),
        ),
        ProcessMeasure::VibrateConcrete { .. } => (
            ("vibration-contact", "The needle must fit fresh concrete and overlap the previous insertion.", "Die Flasche muss in Frischbeton passen und den vorherigen Einstich überlappen."),
            crate::validate_vibration_at(&scene, cursor, input, measure).ok().map(|_| Planned::default()),
        ),
        ProcessMeasure::ShearSheet { .. } => (
            ("shear-contact", "The sheet or blade placement is outside the shear limits.", "Blech oder Messerposition liegen außerhalb der Grenzen der Tafelschere."),
            crate::validate_shear_at(&scene, cursor, input, measure).ok().map(|_| Planned::default()),
        ),
        ProcessMeasure::AirBend { .. } => (
            ("air-bend-contact", "The sheet or press tooling cannot make this bend.", "Das Blech oder das Presswerkzeug kann diese Biegung nicht ausführen."),
            crate::validate_air_bend_at(&scene, cursor, input, measure).ok().map(|_| Planned::default()),
        ),
        ProcessMeasure::AnnularDrill { .. } => (
            ("annular-drill-contact", "The cutter needs an interior through-cut in suitable stock.", "Die Bohrkrone braucht eine durchgehende Bohrung in geeignetem Material."),
            crate::validate_annular_drill_at(&scene, cursor, input, measure).ok().map(|_| Planned::default()),
        ),
        ProcessMeasure::BandSawCurve { .. } => (
            ("band-saw-curve", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::validate_band_saw_at(&scene, cursor, input, measure).ok().map(|_| Planned::default()),
        ),
        ProcessMeasure::ThroughProfile { .. } => (
            ("through-profile", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::validate_through_profile_at(&scene, cursor, input, measure).ok().map(|_| Planned::default()),
        ),
        ProcessMeasure::SpotWeld { .. } => (
            ("spot-weld-contact", "Select two contacting mild-steel sheets and choose a point within electrode reach.", "Zwei anliegende Baustahlbleche und einen Punkt in Reichweite der Elektroden wählen."),
            pair(inputs).and_then(|pair| crate::preview_spot_weld_at(&scene, cursor, pair, measure.clone()).ok()).map(|_| Planned::default()),
        ),
        ProcessMeasure::BlindRivet { .. } => (
            ("blind-rivet-access", "Select two contacting sheets with coaxial through-bores and clear setting travel.", "Zwei anliegende Bleche mit fluchtenden Durchgangsbohrungen und freiem Setzweg wählen."),
            pair(inputs).zip(crate::blind_rivet::tool_from_measure(measure)).zip(measure.pose()).and_then(|((pair, tool), pose)| crate::blind_rivet_preview_at(&scene, cursor, pair, tool, pose).ok().map(|_| Planned::default())),
        ),
        ProcessMeasure::TableRip { .. } => (
            ("table-rip", "Choose a clear rip on certified timber.", "Einen freien Längsschnitt auf geprüftem Holz wählen."),
            crate::table_rip_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::table_rip_rule_context(&plan)), removed_volume: Some(plan.removed_volume) }),
        ),
        ProcessMeasure::DiamondWireCrosscut { .. } => (
            ("diamond-wire-crosscut", "Choose a clear wire crosscut on certified concrete.", "Eine freie Seiltrennstelle auf geprüftem Beton wählen."),
            crate::diamond_wire_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::diamond_wire_rule_context(&plan)), removed_volume: Some(plan.removed_volume) }),
        ),
        ProcessMeasure::ColdSawCrosscut { .. } => (
            ("cold-saw-crosscut", "Choose a clear square cut on a clamped mild-steel bar.", "Eine freie rechtwinklige Trennstelle auf einem gespannten Baustahlprofil wählen."),
            crate::cold_saw_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::cold_saw_rule_context(&plan)), removed_volume: Some(plan.removed_volume) }),
        ),
        ProcessMeasure::SlidingMiter { .. } => (
            ("sliding-miter", "Choose a clear miter on certified timber.", "Einen freien Gehrungsschnitt auf geprüftem Holz wählen."),
            capability.parameters.iter().find(|parameter| parameter.id == "miterAngle").and_then(|angle| crate::sliding_miter_placement_at(&scene, cursor, input, measure.clone(), position, angle.value).ok()).map(|(_, plan)| Planned { context: Some(crate::sliding_miter_rule_context(&plan)), removed_volume: Some(plan.removed_volume) }),
        ),
        ProcessMeasure::PocketJigDrill { .. } => (
            ("pocket-jig", "Select supported timber with a clear jig and through pilot.", "Aufliegendes Holz mit freier Bohrlehre und durchgehendem Pilotloch wählen."),
            crate::pocket_jig_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::pocket_jig_rule_context(&plan)), removed_volume: None }),
        ),
        ProcessMeasure::ThicknesserPass { .. } => (
            ("drum-planer", "The selected timber needs continuous support and a clear planer feed.", "Das gewählte Holz braucht durchgehende Auflage und einen freien Hobelvorschub."),
            crate::drum_planer_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::drum_planer_rule_context(&plan)), removed_volume: Some(plan.removed_volume) }),
        ),
        ProcessMeasure::JointerPass { .. } => (
            ("drum-planer", "The selected timber needs continuous support and a clear planer feed.", "Das gewählte Holz braucht durchgehende Auflage und einen freien Hobelvorschub."),
            crate::drum_planer_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::drum_planer_rule_context(&plan)), removed_volume: Some(plan.removed_volume) }),
        ),
        ProcessMeasure::OrbitalSand { .. } => (
            ("orbital-sand", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::orbital_sand_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::orbital_sand_rule_context(plan.stock_bounds)), removed_volume: None }),
        ),
        ProcessMeasure::WallSawPanel { .. } => (
            ("wall-saw-panel", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::wall_saw_panel_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::wall_saw_panel_rule_context(&plan)), removed_volume: None }),
        ),
        ProcessMeasure::PillarCounterbore { .. } => (
            ("pillar-counterbore", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::pillar_counterbore_placement_at(&scene, cursor, input, measure.clone(), position).ok().and_then(|(snapped, plan)| match snapped {
            ProcessMeasure::PillarCounterbore { station, .. } => Some(Planned { context: Some(crate::pillar_counterbore_rule_context(&plan, station)), removed_volume: None }),
            _ => None,
        }),
        ),
        ProcessMeasure::HollowChiselMortise { .. } => (
            ("hollow-chisel-mortise", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::hollow_chisel_mortise_placement_at(&scene, cursor, input, measure.clone(), position).ok().and_then(|(snapped, plan)| match snapped {
            ProcessMeasure::HollowChiselMortise { datum, .. } => Some(Planned { context: Some(crate::hollow_chisel_mortise_rule_context(&plan, datum)), removed_volume: None }),
            _ => None,
        }),
        ),
        ProcessMeasure::CuringCompoundSpray { .. } => (
            ("curing-compound-spray", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::curing_compound_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::curing_compound_rule_context(&plan)), removed_volume: None }),
        ),
        ProcessMeasure::CncRouterSlotRoute { .. } => (
            ("cnc-router-slot", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::cnc_router_slot_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::cnc_router_slot_rule_context(&plan)), removed_volume: None }),
        ),
        ProcessMeasure::FloorSawCrosscut { .. } => (
            ("floor-saw-crosscut", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::floor_saw_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::floor_saw_rule_context(&plan)), removed_volume: None }),
        ),
        ProcessMeasure::NailGunContact { .. } => (
            ("nail-gun-contact", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::nail_gun_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: None, removed_volume: None }),
        ),
        ProcessMeasure::RotaryHammerAnchorBore { .. } => (
            ("rotary-hammer-bore", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::rotary_hammer_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::rotary_hammer_rule_context(&plan)), removed_volume: None }),
        ),
        ProcessMeasure::ScrewGunDrive { .. } => (
            ("screw-gun-drive", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::wood_screw_gun_placement_at(&scene, cursor, input, measure.clone(), position).ok().and_then(|(snapped, plan)| match snapped {
            ProcessMeasure::ScrewGunDrive { datum, .. } => Some(Planned { context: Some(crate::wood_screw_gun_rule_context(&plan, datum)), removed_volume: None }),
            _ => None,
        }),
        ),
        ProcessMeasure::AngleGrinderParting { .. } => (
            ("angle-grinder-parting", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::angle_grinder_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::angle_grinder_rule_context(&plan)), removed_volume: None }),
        ),
        ProcessMeasure::DiamondPowerCrosscut { .. } => (
            ("diamond-power-crosscut", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::diamond_power_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::diamond_power_rule_context(plan.stock_bounds)), removed_volume: None }),
        ),
        ProcessMeasure::PalletizeLayer { .. } => (
            ("palletize-layer", "The machine cannot work at this position.", "Die Maschine kann an dieser Stelle nicht arbeiten."),
            crate::palletizer_target_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: None, removed_volume: None }),
        ),
        ProcessMeasure::CircularCrosscut { .. } => (
            ("circular-crosscut", "Choose a clear crosscut on certified timber.", "Eine freie Trennstelle auf geprüftem Holz wählen."),
            crate::circular_crosscut_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::circular_crosscut_rule_context(&plan)), removed_volume: Some(plan.removed_volume) }),
        ),
        ProcessMeasure::ChainBarCrosscut { .. } => (
            ("chain-crosscut", "Choose a clear crosscut on stock matching the installed chain.", "Eine freie Trennstelle auf dem zur Kette passenden Rohling wählen."),
            crate::chain_crosscut_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::chain_crosscut_rule_context(&plan)), removed_volume: Some(plan.removed_volume) }),
        ),
        ProcessMeasure::HorizontalBandCrosscut { .. } => (
            ("horizontal-band-station", "Choose a clear crosscut station on a clamped mild-steel bar.", "Eine freie Trennstelle auf einem gespannten Baustahlprofil wählen."),
            crate::horizontal_band_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::horizontal_band_rule_context(&plan)), removed_volume: Some(plan.removed_volume) }),
        ),
        ProcessMeasure::DadoCut { .. } => (
            ("dado-travel", "Choose a clear fence line on timber within the table travel.", "Eine freie Anschlaglinie auf Holz im Tischverfahrweg wählen."),
            crate::dado_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::dado_rule_context(&plan)), removed_volume: Some(plan.removed_volume) }),
        ),
        ProcessMeasure::WallChaserTwinKerf { .. } => (
            ("wall-chaser-clearance", "Choose an unobstructed concrete top-face datum.", "Einen freien Bezugspunkt auf der Betonoberseite wählen."),
            crate::wall_chaser_placement_at(&scene, cursor, input, measure.clone(), position).ok().map(|(_, plan)| Planned { context: Some(crate::wall_chaser_rule_context(&plan)), removed_volume: None }),
        ),
        ProcessMeasure::BiscuitJoinerSlot { .. } => (
            ("biscuit-joiner-clearance", "Choose the timber edge at the blade height.", "Die Holzkante auf Blatthöhe wählen."),
            crate::biscuit_joiner_plan_at(&scene, cursor, input, measure).ok().map(|plan| Planned { context: Some(crate::biscuit_joiner_rule_context(&plan)), removed_volume: None }),
        ),
        ProcessMeasure::ForstnerBore { .. } => (
            ("forstner-bore-clearance", "Choose an unobstructed position on the timber top face.", "Eine freie Position auf der Holzoberseite wählen."),
            crate::forstner_bore_plan_at(&scene, cursor, input, measure).ok().map(|plan| Planned { context: Some(crate::forstner_bore_rule_context(&plan)), removed_volume: None }),
        ),
        ProcessMeasure::TwistDrill { .. } => (
            ("twist-drill-feed", "Choose a clear position on a suitable top face within the drill stroke.", "Eine freie Position auf einer geeigneten Oberseite innerhalb des Bohrhubs wählen."),
            crate::twist_drill_plan_at(&scene, cursor, input, measure).ok().map(|plan| Planned { context: Some(plan.validation_context()), removed_volume: None }),
        ),
        _ => return None,
    };
    Some(planned.ok_or_else(|| Refused { rule_id, message: CatalogText::new(english, german) }))
}
