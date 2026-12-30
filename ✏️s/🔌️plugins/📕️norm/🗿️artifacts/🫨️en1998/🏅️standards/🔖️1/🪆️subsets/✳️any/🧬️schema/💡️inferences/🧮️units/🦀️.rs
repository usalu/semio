//! 🧮️ EN 1998 check units in exactly the order of `check_full_seismic`: integrity (annex gate, site, references), then per part its not-applicable verdict and its rows; buildings run as slow (T2) units that poll the cancel token and report progress.

use super::{check_full_seismic_scoped, Scope};
use semio_s_artifact_norm_en1998_model::En1998Snapshot;
use semio_s_plugin_norm_compliance::{incremental_evaluation::{CheckUnit, CostTier, Rows, UnitSource}, AnnexChoice};

/// 🧮️ The unit source of the EN 1998 seismic subject: `SharedEvaluation<En1998Units>` is the one evaluation path of editor and viewer.
pub struct En1998Units;

type Group = Rows<En1998Snapshot>;

const ROW_COLLECTIONS: [&str; 19] = ["buildings", "bridges", "assessments", "silos", "tanks", "foundations", "retainingWalls", "towers", "soilLayers", "diaphragms", "accelerograms", "piers", "bearings", "placements", "tieBeams", "slopes", "isolationSystems", "pierBases", "cases"];

/// 🌍️ What the spectrum of the EN annex reads outside the site: the ground type follows the soil layers of the foundations, so every row that draws on the spectrum depends on them; the DE annex names its ground combination in the site.
const SPECTRUM_GROUND: [&str; 4] = ["foundations.*.id", "soilLayers.*.foundationId", "soilLayers.*.thicknessM", "soilLayers.*.shearWaveVelocityMS"];

fn part(rows: Group, name: &'static str) -> Group {
    rows.part(name, move |d| check_full_seismic_scoped(d, Scope::Part(name), &mut |_| true).checks)
}

fn group<T>(mut rows: Group, items: &[T], tag: &'static str, id: impl Fn(&T) -> &str, tier: CostTier, extra: &[&str]) -> Group {
    for (index, item) in items.iter().enumerate() {
        rows = rows.row(tag, tag, index, id(item), tier, extra, move |d: &En1998Snapshot| check_full_seismic_scoped(d, Scope::Row(tag, index), &mut |_| true).checks);
    }
    rows
}

impl UnitSource for En1998Units {
    type Document = En1998Snapshot;

    const OWNERS: semio_s_plugin_norm_compliance::Owners = semio_s_plugin_norm_compliance::Owners::new(&["buildings", "bridges", "assessments", "silos", "tanks", "foundations", "retainingWalls", "towers", "soilLayers", "diaphragms", "accelerograms", "piers", "bearings", "joints", "tieBeams", "slopes", "isolationSystems", "pierBases", "cases", "tankShellAssessments"], &["en1998.1.buildings.na", "en1998.2.na", "en1998.3.na", "en1998.4.silo.na", "en1998.4.tank.na", "en1998.5.foundation.na", "en1998.5.wall.na", "en1998.5.tie-beam.na", "en1998.5.slope.na", "en1998.6.na", "en1998.cancelled", "en1998.site.", "en1998.integrity."]);

    fn units(d: &En1998Snapshot) -> Vec<CheckUnit<En1998Snapshot>> {
        let mut rows = Rows::except(d, &ROW_COLLECTIONS).global(|d| check_full_seismic_scoped(d, Scope::Part("integrity"), &mut |_| true).checks);
        let ground: &[&str] = if d.annex == AnnexChoice::En { &SPECTRUM_GROUND } else { &[] };
        rows = part(rows, "buildings-na");
        for (index, building) in d.buildings.iter().enumerate() {
            let next = format!("buildings.{}", index + 1);
            rows = rows.slow("buildings", "buildings", index, &building.id, CostTier::T2, &[ground, &["diaphragms", "accelerograms", next.as_str()]].concat(), move |d: &En1998Snapshot, progress, token| {
                check_full_seismic_scoped(d, Scope::Row("buildings", index), &mut |fraction| {
                    progress.report(fraction);
                    !token.is_cancelled()
                })
                .checks
            });
        }
        rows = part(rows, "bridges-na");
        rows = group(rows, &d.bridges, "bridges", |e| e.id.as_str(), CostTier::T0, &[ground, &["piers", "bearings"]].concat());
        rows = group(rows, &d.isolation_systems, "isolationSystems", |e| e.id.as_str(), CostTier::T0, &[ground, &["bridges", "buildings"]].concat());
        rows = group(rows, &d.pier_bases, "pierBases", |e| e.id.as_str(), CostTier::T0, &[ground, &["bridges", "piers", "bearings"]].concat());
        rows = part(rows, "assessments-na");
        rows = group(rows, &d.assessments, "assessments", |e| e.id.as_str(), CostTier::T0, &[ground, &["assessments.*.id", "buildings", "cases"]].concat());
        rows = part(rows, "silos-na");
        rows = group(rows, &d.silos, "silos", |e| e.id.as_str(), CostTier::T0, ground);
        rows = part(rows, "tanks-na");
        rows = group(rows, &d.tanks, "tanks", |e| e.id.as_str(), CostTier::T0, &[ground, &["tanks.*.id", "tankShellAssessments"]].concat());
        rows = part(rows, "foundations-na");
        rows = group(rows, &d.foundations, "foundations", |e| e.id.as_str(), CostTier::T1, &[ground, &["buildings", "soilLayers", "slopes"]].concat());
        rows = part(rows, "walls-na");
        rows = group(rows, &d.retaining_walls, "retainingWalls", |e| e.id.as_str(), CostTier::T0, &[ground, &["buildings"]].concat());
        rows = part(rows, "tie-beams-na");
        rows = group(rows, &d.tie_beams, "tieBeams", |e| e.id.as_str(), CostTier::T0, &[ground, &["foundations", "buildings"]].concat());
        rows = part(rows, "slopes-na");
        rows = group(rows, &d.slopes, "slopes", |e| e.id.as_str(), CostTier::T1, &[ground, &["soilLayers", "foundations"]].concat());
        rows = part(rows, "towers-na");
        rows = group(rows, &d.towers, "towers", |e| e.id.as_str(), CostTier::T0, ground);
        rows = group(rows, &d.cases, "cases", |case| case.id.as_str(), CostTier::T0, &["assessments", "cases.*.id"]);
        rows.finish()
    }
}
