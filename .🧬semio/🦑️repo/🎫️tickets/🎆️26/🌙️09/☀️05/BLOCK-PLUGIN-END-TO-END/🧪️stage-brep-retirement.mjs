import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { createPatch } from "diff";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = process.cwd();
const ticket = dirname(fileURLToPath(import.meta.url));
const file = "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🦀️.rs";
const testFile = "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🦀️.rs";
const original = readFileSync(join(root, file), "utf8");
let result = original;
function replace(old, next) {
  if (result.split(old).length !== 2) throw new Error(`expected exactly one anchor: ${old}`);
  result = result.replace(old, next);
}
replace("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Unit", "#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]\npub enum Unit");
replace("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Frame", "#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]\npub enum Frame");
replace("#[derive(Clone, Debug, PartialEq, Eq)]\npub enum Refusal", "#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]\npub enum Refusal");
replace("#[derive(Clone, Debug, PartialEq, Eq)]\npub enum FaceFailure", "#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]\npub enum FaceFailure");
replace("#[derive(Clone, Debug, PartialEq)]\npub struct AdmittedBrep", "#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]\npub struct AdmittedBrep");
replace("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Approximation", "#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]\npub struct Approximation");
replace("#[derive(Clone, Debug, PartialEq)]\npub struct Preview {", "#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]\npub struct Preview {");
replace("pub struct PreviewJob {", "#[derive(semio_framework_value::RetireOwned)]\npub struct PreviewJob {");
replace("pub struct PreviewJob {\n    source: AdmittedBrep,", "pub struct PreviewJob {\n    source: Option<AdmittedBrep>,");
replace("Ok(Self { source, body, faces, current: 0,", "Ok(Self { source: Some(source), body, faces, current: 0,");
replace("let scale = match self.source.unit {", "let scale = match self.source.as_ref().unwrap().unit {");
replace("match self.source.frame { Frame::YUp", "match self.source.as_ref().unwrap().frame { Frame::YUp");
replace("            let convert = |values: &[f32], scale: f64|", "            let frame = self.source.as_ref().unwrap().frame;\n            let convert = |values: &[f32], scale: f64|");
replace("match self.source.as_ref().unwrap().frame { Frame::YUp", "match frame { Frame::YUp");
replace("    pub fn step(&mut self, budget: usize) -> Result<Progress, Refusal> {\n        use semio_framework_3d_brep_tessellation::{TessellationInput, TessellationPhase, TessellationStep};", `    pub fn step(&mut self, budget: usize) -> Result<Progress, Refusal> {
        let mut completed = None;
        let result = self.step_with_handoff(budget, &mut completed);
        if let Some(job) = completed { let _ = job.into_mesh(); }
        result
    }

    /// 📦️ Advances one face and transfers its original completed job for caller-funded retirement.
    pub fn step_with_handoff(&mut self, budget: usize, completed: &mut Option<semio_framework_3d_brep_tessellation::TessellationJob>) -> Result<Progress, Refusal> {
        if completed.is_some() { return Err(Refusal::Unfinished); }
        use semio_framework_3d_brep_tessellation::{TessellationInput, TessellationPhase, TessellationStep};`);
replace("            let Some((mesh, report)) = self.job.take().unwrap().into_mesh() else { return Err(self.fail(index, FaceFailure::Kernel)); };", `            let Some((mesh, report)) = self.job.as_mut().unwrap().take_mesh() else { return Err(self.fail(index, FaceFailure::Kernel)); };
            *completed = self.job.take();`);
replace("    /// 🛑️ Stop an unfinished preview; the source itself remains unchanged.", `    /// 🧹️ Transfers all remaining preview state into the typed retirement owner.
    pub fn detach_retirement(self) -> semio_framework_value::retirement::controlled::ControlledRetirement<Self> {
        semio_framework_value::retirement::controlled::ControlledRetirement::new(self).unwrap_or_else(|_| panic!("preview owner requires typed retirement"))
    }

    /// 🛑️ Stop an unfinished preview; the source itself remains unchanged.`);
replace(`        let approximation = Approximation { unit: self.source.unit, requested_deflection: 0.01, maximum_chordal: self.maximum_chordal, single_precision: true };
        Ok(Preview { source: self.source, positions: self.positions, normals: self.normals, indices: self.indices, approximation })`, `        let source = self.source.take().unwrap();
        let approximation = Approximation { unit: source.unit, requested_deflection: 0.01, maximum_chordal: self.maximum_chordal, single_precision: true };
        Ok(Preview { source, positions: self.positions, normals: self.normals, indices: self.indices, approximation })`);
replace("    /// 📦️ Retire the job and return a complete, explicitly approximate preview.", `    /// 📤️ Transfers a complete preview and the remaining owner for caller-funded retirement.
    pub fn finish_with_handoff(mut self) -> Result<(Preview, semio_framework_value::retirement::controlled::ControlledRetirement<Self>), (Refusal, semio_framework_value::retirement::controlled::ControlledRetirement<Self>)> {
        let refusal = self.failure.take().or_else(|| if self.cancelled { Some(Refusal::Cancelled) } else if self.current != self.faces.len() || self.job.is_some() { Some(Refusal::Unfinished) } else { None });
        if let Some(refusal) = refusal { return Err((refusal, self.detach_retirement())); }
        let source = self.source.take().unwrap();
        let approximation = Approximation { unit: source.unit, requested_deflection: 0.01, maximum_chordal: self.maximum_chordal, single_precision: true };
        let preview = Preview { source, positions: std::mem::take(&mut self.positions), normals: std::mem::take(&mut self.normals), indices: std::mem::take(&mut self.indices), approximation };
        Ok((preview, self.detach_retirement()))
    }

    /// 📦️ Retire the job and return a complete, explicitly approximate preview.`);
const oldTests = readFileSync(join(root, testFile), "utf8");
const test = `
fn retire_preview_owner_finitely<T: semio_framework_value::RetireOwned>(mut owner: semio_framework_value::retirement::controlled::ControlledRetirement<T>) {
    use semio_framework_value::{AuthoringWallet, retained_clone::RetainedCloneGrant};
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 1024 };
    let mut wallet = AuthoringWallet::new(grant, 1_000_000);
    let mut turns = 0;
    while !owner.terminal_is_empty() {
        let demand = owner.next_demand(0).unwrap();
        let body = demand.copy_bytes;
        let (turn, _) = wallet.run_settled(grant, 1 << 20, |effect| owner.step(body, effect)).unwrap().expect("finite grant admits retirement");
        let receipt = turn.result.unwrap();
        assert!(receipt.progress().fits(grant));
        wallet.post(receipt.progress()).unwrap();
        turns += 1;
        assert!(turns < 10000);
    }
}

#[test]
fn preview_cancel_retirement_uses_finite_grants() {
    let mut job = PreviewJob::start(admit("triangle", "m", "right-handed-z-up", triangle()).unwrap()).unwrap();
    job.step(1).unwrap();
    job.cancel();
    let (refusal, owner) = match job.finish_with_handoff() { Ok(_) => panic!("cancelled preview published"), Err(result) => result };
    assert_eq!(refusal, Refusal::Cancelled);
    retire_preview_owner_finitely(owner);
}

#[test]
fn completed_face_handoff_is_retired_with_finite_grants() {
    let mut job = PreviewJob::start(admit("triangle", "m", "right-handed-z-up", triangle()).unwrap()).unwrap();
    let mut completed = None;
    for _ in 0..1000 {
        let progress = job.step_with_handoff(1, &mut completed).unwrap();
        if progress.phase == Phase::Complete { break; }
    }
    retire_preview_owner_finitely(completed.take().expect("completed face owner").detach_retirement());
    let (preview, owner) = job.finish_with_handoff().unwrap_or_else(|_| panic!("completed preview"));
    assert_eq!(preview.indices().len(), 3);
    retire_preview_owner_finitely(owner);
    retire_preview_owner_finitely(semio_framework_value::retirement::controlled::ControlledRetirement::new(preview).unwrap_or_else(|_| panic!("preview retirement")));
}
`;
const diff = createPatch(file, original, result, "live", "proposed") + createPatch(testFile, oldTests, oldTests + test, "live", "proposed");
const output = join(ticket, "🗑️generated", "brep-retirement.patch");
mkdirSync(dirname(output), { recursive: true });
writeFileSync(output, diff);
console.log(`staged ${output}`);
