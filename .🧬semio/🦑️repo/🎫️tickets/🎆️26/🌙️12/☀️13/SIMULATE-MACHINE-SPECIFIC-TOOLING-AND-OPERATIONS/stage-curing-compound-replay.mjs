import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const candidate = import.meta.dir + "/";
const edits = [];
const read = file => globalThis.curingCompoundPrefix?.get(file) ?? readDisk(file,"utf8");
const once = (source, anchor, next) => {
    assert.equal(source.split(anchor).length,2,anchor);
    return source.replace(anchor, () => next);
};
async function edit(file, change) {
    const path = root + file;
    const before = await read(path);
    edits.push([path,before,change(before)]);
}
async function add(file, source) {
    const path = root + file;
    assert(!(await Bun.file(path).exists()) && !globalThis.curingCompoundPrefix?.has(path));
    edits.push([path,null,source]);
}

const planner = await readDisk(candidate + "curing-compound-spray.rs","utf8");
await add("🛠️machine-planning/🌫️curing-compound/🦀️.rs",planner + `
use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure, StockMaterial};

#[derive(Clone, Copy, Debug)]
pub struct MembraneCoat {
    pub footprint: Patch,
    pub top_z: f64,
    pub application_delay: f64,
    pub wet_volume: f64,
    pub film: f64,
}

impl MembraneCoat {
    /// 🚚️ Moves a preserved coating along with its certified member.
    pub fn translated(mut self, offset: [f64; 3]) -> Self {
        for point in &mut self.footprint {
            point[0] += offset[0];
            point[1] += offset[1];
        }
        self.top_z += offset[2];
        self
    }
}

/// 🧴️ Resolves the installed measure against certified stock, existing film and live obstructions.
pub fn certified_spray(
    stock: Option<(StockMaterial, Bounds)>,
    measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item = Bounds>,
    existing: &[MembraneCoat],
) -> Result<SprayPlan, &'static str> {
    let Some((StockMaterial::FreshConcrete, bounds)) = stock else { return Err("curing compound requires certified fresh concrete"); };
    let ProcessMeasure::CuringCompoundSpray {
        width, length, film, delay, standoff, fan, flow, speed, efficiency, nozzle_radius, chassis_size,
        traverse, datum, surface_ready,
    } = measure else { return Err("expected curing compound spray"); };
    let unit = Sprayer {
        width: *width, length: *length, film: *film, delay: *delay, standoff: *standoff, fan: *fan, flow: *flow,
        speed: *speed, efficiency: *efficiency, nozzle_radius: *nozzle_radius, chassis_size: *chassis_size, traverse: *traverse,
    };
    let occupied: Vec<_> = occupied.into_iter().collect();
    let coated: Vec<_> = existing.iter().map(|coat| coat.footprint).collect();
    plan_spray(bounds, *datum, true, *surface_ready, unit, &occupied, &coated).map_err(|refusal| match refusal {
        Refusal::Invalid | Refusal::Fan | Refusal::Dose => "curing compound nozzle or dose is outside calibration",
        Refusal::Material | Refusal::Surface | Refusal::Timing => "fresh concrete surface or application delay is not ready",
        Refusal::Coverage | Refusal::Datum | Refusal::Travel => "curing compound feed does not fit the selected top face",
        Refusal::Obstruction | Refusal::Overlap => "curing compound path has an obstruction or overlaps existing membrane",
    })
}
`);
await add("🧪️tests/🧫️cases/curing-compound-spray.json",await readDisk(candidate + "curing-compound-spray.json","utf8"));
await add("🧪️tests/🔬️unit/🌫️curing-compound/replay/🦀️.rs",await readDisk(candidate + "curing-compound-replay-law.rs","utf8"));
await edit("🧪️tests/🔬️machine-replay/🦀️.rs",source => source.trimEnd() +
    '\n#[path = "../🔬️unit/🌫️curing-compound/replay/🦀️.rs"]\nmod curing_compound_replay;\n');
await edit("🛠️machine-planning/🦀️.rs",source => source.trimEnd() +
    '\n\n#[path = "🌫️curing-compound/🦀️.rs"]\npub mod curing_compound;\n');
await edit("🦀️.rs",source => {
    source = once(source,"pub use evaluation::{","pub use evaluation::{curing_compound_plan_at,");
    return once(source,"pub use semio_s_artifact_process_process3d_machine_planning::{",
        "pub use semio_s_artifact_process_process3d_machine_planning::{curing_compound,");
});
await edit("🌳tree/🦀️.rs",source => once(source,"    WetCure,","    WetCure,\n    CuringCompoundSpray,"));
await edit("🌳tree/🧮️evaluation/🦀️.rs",source => {
    source = once(source,"struct PieceRecord {","struct PieceRecord {\n    membrane_coats: Vec<crate::curing_compound::MembraneCoat>,");
    const coverage = "    pub orbital_coverage: Vec<OrbitalCoverage>,";
    assert.equal(source.split(coverage).length,3);
    source = source.replaceAll(coverage,coverage + "\n    pub membrane_coats: Vec<crate::curing_compound::MembraneCoat>,");
    const noCoverage = "orbital_coverage: Vec::new(),";
    assert.equal(source.split(noCoverage).length,2);
    source = once(source,noCoverage,noCoverage + " membrane_coats: Vec::new(),");
    const lastCoverage = "orbital_coverage: Vec::new() })";
    source = once(source,lastCoverage,"orbital_coverage: Vec::new(), membrane_coats: Vec::new() })");
    source = once(source,"orbital_coverage: record.orbital_coverage.clone(),","orbital_coverage: record.orbital_coverage.clone(), membrane_coats: record.membrane_coats.clone(),");
    source = once(source,"orbital_coverage: piece.orbital_coverage.clone() })","orbital_coverage: piece.orbital_coverage.clone(), membrane_coats: piece.membrane_coats.clone() })");
    source = once(source,"        moved.curing = input.curing;","        moved.membrane_coats = input.membrane_coats.iter().map(|coat| coat.translated(offset)).collect();\n        moved.curing = input.curing;");
    const before = "    if let ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, pose } = measure {";
    source = once(source,before,`    if let ProcessMeasure::CuringCompoundSpray { delay, .. } = measure {
        if input.membrane_coats.len() >= 128 { return Err(BrepError::InvalidInput("too many modeled membrane passes".into())); }
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min, input.bounds.max]));
        let plan = crate::curing_compound::certified_spray(stock, measure, std::iter::empty(), &input.membrane_coats)
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        let mut output = input.clone();
        output.membrane_coats.push(crate::curing_compound::MembraneCoat {
            footprint: plan.footprint, top_z: input.bounds.max[2], application_delay: *delay,
            wet_volume: plan.wet_volume, film: plan.applied_film,
        });
        return Ok(StepResult { outputs: vec![output], component: None, failure: None });
    }
` + before);
    const kind = "        ProcessMeasure::WetCure { .. } => TreeMeasureKind::WetCure,";
    source = once(source,kind,kind + "\n        ProcessMeasure::CuringCompoundSpray { .. } => TreeMeasureKind::CuringCompoundSpray,");
    const validation = "            let result = if let Err(reason) = validation {";
    source = once(source,validation,`            let validation = validation.and_then(|()| {
                if !matches!(step.measure, ProcessMeasure::CuringCompoundSpray { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material, [input_record.bounds.min, input_record.bounds.max]));
                let occupied = assembly.slots.iter().enumerate().filter(|(index, slot)| *index != input && slot.consumer.is_none())
                    .map(|(_, slot)| [slot.record.bounds.min, slot.record.bounds.max]);
                crate::curing_compound::certified_spray(stock, &step.measure, occupied, &input_record.membrane_coats).map(|_| ())
            });
` + validation);
    const preview = "/// 🌙️ Plans the crescent against the selected certified timber edge and live fixtures.";
    return once(source,preview,`/// 🧴️ Resolves the metered spray and recovers the selected member's current membrane state.
pub fn curing_compound_plan_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure,
) -> Result<crate::curing_compound::SprayPlan, BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let selected = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("curing compound needs a live fresh concrete member".into()))?;
            let occupied = tree.leaves().filter(|piece| piece.id != input).map(|piece| piece.bounds);
            crate::curing_compound::certified_spray(selected.certified_stock, measure, occupied, &selected.membrane_coats)
                .map_err(|reason| BrepError::InvalidInput(reason.into()))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

` + preview);
});
for (const [path,,value] of edits) {
    if (!path.endsWith(".rs")) continue;
    const fmt = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {
        stdin: Buffer.from(value), stdout: "ignore", stderr: "pipe",
    });
    assert.equal(fmt.exitCode,0,path + " " + fmt.stderr.toString());
}
export const plannedEdits = edits;
console.log("Curing compound replay, selected member and neutral native law staged across " + edits.length + " paths.");
