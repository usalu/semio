from pathlib import Path
import re
r=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine")
i=r/"🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu"
s=r/"🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging"
w=r/"🎯️targets/🧊️wgpu/🧊️renderer"
t=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END")
def dump(p,regex,margin=4):
 a=p.read_text().splitlines(); ns=[n for n,l in enumerate(a) if re.search(regex,l)]; print(p.relative_to(r) if p.is_relative_to(r) else p)
 last=-1
 for n in ns:
  start=max(last,n-margin,0); end=min(n+margin+1,len(a)); print("\n".join(f"{j+1}: {a[j]}" for j in range(start,end))); last=end

from hashlib import sha256
import json
from zipfile import ZipFile, ZIP_DEFLATED

generated = t/"🗑️generated"
output, bases, dependencies = {}, {}, {}
retained = "wgpu-retained-scene-frame-dec13"
group = "wgpu-group-renderer-composed-dec13"
present = "wgpu-final-present-input-commit-dec13"
ui = Path("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu")
shell = s/"🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs"
hosting = "semio_ui_wgpu_hosting::scene_slots"
batch_ty = hosting+"::SceneFrameOutputBatch"

def digest(data):
    return sha256(data).hexdigest()

def original(path, dependency=None):
    k = str(path)
    local = path.read_bytes() if path.exists() else None
    local_hash = None if local is None else digest(local)
    if dependency:
        with ZipFile(generated/(dependency+".zip")) as z:
            expected = json.loads(z.read("stage.json"))["bases"][k]
            assert local_hash == expected, (k, expected, local_hash)
            local = z.read("tree/"+k)
            dependencies[k] = {"stage": dependency, "sha256": digest(local)}
    bases[k] = local_hash
    return local.decode()

def edit(text, old, new, count=1):
    assert text.count(old) == count, (old, text.count(old), count)
    return text.replace(old, new)

def put(path, text):
    assert str(path) in bases
    output[str(path)] = text.encode()

path = ui/"📨️scene_slots/🎁️frame-output/🦀️.rs"
src = original(path, retained)
src = edit(src, "    /// 📏 Quotes the next retained retirement unit.", """    /// 🛠️ Advances private preparation before sealing.
    fn prepare_step(&mut self, _grant: RetainedCloneGrant) -> (Result<bool, ()>, RetainedCloneProgress) {
        (Ok(true), RetainedCloneProgress::default())
    }

    /// 📏 Quotes the next retained retirement unit.""")
src = edit(src, "    pub fn next_close_demand(&self)", """    /// 🛠️ Advances private preparation from a funded grant.
    pub fn prepare_step(&mut self, grant: RetainedCloneGrant) -> (Result<bool, ()>, RetainedCloneProgress) {
        if !self.prepare_admitted(grant) {
            return (Ok(false), RetainedCloneProgress::default());
        }
        self.payload.as_deref_mut().map_or_else(
            || (Ok(true), RetainedCloneProgress::default()),
            |payload| payload.prepare_step(grant),
        )
    }

    pub fn next_close_demand(&self)""")
src = edit(src, "RetainedCloneProgress { released_bytes: demand.maximum_release_bytes,", "RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes,")
src += '''

/// 🧺 Carries prepared document outputs in their paint order through one shell frame.
#[derive(Default)]
pub struct SceneFrameOutputBatch {
    documents: [SceneFrameOutput; 16],
    len: usize,
    occupied: usize,
    failed: bool,
    retiring: bool,
}

impl SceneFrameOutputBatch {
    pub fn is_empty(&self) -> bool { self.occupied == 0 }

    pub fn failed(&self) -> bool { self.failed }

    pub fn reject_document(&mut self) { self.failed = true; }

    pub fn document_count(&self) -> usize { self.len }

    /// 🪪 Revalidates a nonempty handoff before the document advances its draw append.
    pub fn admit_document(&mut self) -> bool {
        if self.retiring || self.len == self.documents.len() {
            self.failed = true;
        }
        !self.failed
    }

    /// 📥 Transfers a sealed document in place without allocating.
    pub fn push_prepared(&mut self, output: &mut SceneFrameOutput) -> bool {
        if output.is_empty() {
            return true;
        }
        if !output.is_sealed() || output.retiring || !self.admit_document() {
            self.failed = true;
            return false;
        }
        self.documents[self.len] = std::mem::take(output);
        self.len += 1;
        self.occupied += 1;
        true
    }

    /// 📤 Transfers a prepared document payload to the enclosing acceptance path.
    pub fn take_prepared<T: SceneFrameEffects>(&mut self, index: usize) -> Option<Box<T>> {
        if self.failed || self.retiring {
            return None;
        }
        let output = self.documents.get_mut(index)?.take_prepared::<T>()?;
        self.occupied -= 1;
        Some(output)
    }

    pub fn next_close_demand(&self) -> RetainedCloneGrant {
        self.documents[..self.len].iter().rfind(|output| !output.is_empty())
            .map_or_else(RetainedCloneGrant::default, SceneFrameOutput::next_close_demand)
    }

    /// ♻️ Releases at most one retirement unit and disables further transfers.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Option<RetainedCloneProgress> {
        self.retiring = true;
        let output = self.documents[..self.len].iter_mut().rfind(|output| !output.is_empty())?;
        let progress = output.close_step(grant)?;
        if output.is_empty() {
            self.occupied -= 1;
        }
        Some(progress)
    }
}
'''
put(path, src)
path = ui/"📨️scene_slots/🦀️.rs"
src = original(path, retained)
src = edit(src, "SceneFrameEffects, SceneFrameOutput};", "SceneFrameEffects, SceneFrameOutput, SceneFrameOutputBatch};")
src = edit(src, "    /// 📋 Completes private preflight", """    /// 🪪 Checks the enclosing frame sink before a nonempty output can begin or advance append.
    fn admit_retained_frame_handoff(&mut self) -> bool { false }

    /// 📋 Completes private preflight""")
put(path, src)
path = ui/"⚙️engine/🖥️frame-into-step-and-frame/🦀️.rs"
src = original(path, retained)
src = edit(src, "                    if !frame.scene_output.is_sealed() {", """                    if !host.admit_retained_frame_handoff() {
                        frame.phase = RetainedPaintPhase::Fault;
                        frame.fault_site = Some("publish-scene-capacity");
                        return UiFrameStep::Pending;
                    }
                    if !frame.scene_output.is_sealed() {""")
put(path, src)

path = i/"🖱️scene-interaction/🦀️.rs"
src = original(path)
src = edit(src, "pub struct FrameworkSceneHost<'ctx> {", "pub struct FrameworkSceneHost<'ctx> {\n    pub frame_effects: Option<&'ctx mut "+batch_ty+">,")
src = edit(src, "impl "+hosting+"::SceneHost for FrameworkSceneHost<'_> {", """impl semio_ui_wgpu_hosting::scene_slots::SceneHost for FrameworkSceneHost<'_> {
    fn admit_retained_frame_handoff(&mut self) -> bool {
        self.frame_effects.as_mut().is_some_and(|effects| effects.admit_document())
    }

    fn prepare_retained_frame_step(
        &mut self,
        output: &mut semio_ui_wgpu_hosting::scene_slots::SceneFrameOutput,
        grant: semio_framework_job::RetainedCloneGrant,
        progress: &mut semio_framework_job::RetainedCloneProgress,
    ) -> semio_ui_wgpu_hosting::scene_slots::ScenePaintStep {
        use semio_ui_wgpu_hosting::scene_slots::ScenePaintStep;
        let (result, work) = output.prepare_step(grant);
        *progress = work;
        match result {
            Ok(false) => ScenePaintStep::Pending,
            Ok(true) => ScenePaintStep::Complete,
            Err(()) => {
                if let Some(effects) = self.frame_effects.as_mut() {
                    effects.reject_document();
                }
                ScenePaintStep::Fault
            }
        }
    }

    fn handoff_retained_frame(&mut self, output: &mut semio_ui_wgpu_hosting::scene_slots::SceneFrameOutput) {
        if let Some(effects) = self.frame_effects.as_mut() {
            effects.push_prepared(output);
        }
    }
""")
put(path,src)

path = i/"📄️retained-document-consumer/🦀️.rs"
src = original(path)
src = edit(src, "pub use semio_ui_wgpu_engine::UiSurfaceToken;", "pub use semio_ui_wgpu_engine::UiSurfaceToken;\npub use "+batch_ty+";")
src = edit(src, "    step:&mut semio_framework_job::StepContext<'_>,\n) -> bool {\n    cursor.own_work = false;", "    frame_effects: Option<&mut "+batch_ty+">,\n    step:&mut semio_framework_job::StepContext<'_>,\n) -> bool {\n    cursor.own_work = false;")
src = edit(src, "let mut scene_host = FrameworkSceneHost {", "let mut scene_host = FrameworkSceneHost {\n                    frame_effects,")
put(path,src)

shell_batch_ty = "semio_renderer_wgpu_ui_engine::retained_document_consumer::SceneFrameOutputBatch"
child_names = (
    "render_main_window_step", "render_panel_step", "render_mobile_panel_step",
    "render_panel_document_opportunity", "paint_window_measures_step",
    "paint_window_projection_step", "paint_window_pane_body_step", "render_hub_workspace_step",
)
child_call = re.compile(r"\b("+"|".join(child_names)+r")\(")
targets = (
    shell,
    s/"🪀️view-panels/🧰️window-actions-and-commands/🦀️.rs",
    s/"🍱️view-chrome/⚓️dock-model-and-measures/🦀️.rs",
    s/"🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs",
    s/"🍱️view-chrome/🧱️chrome-paint-and-navbar/🦀️.rs",
    s/"🗨️view-overlays/💬️chrome-dialog-and-tooltips/🦀️.rs",
)
for path in targets:
    src = original(path)
    src, signatures = re.subn(
        r"(pub fn (?:"+"|".join(child_names)+r")\([\s\S]*?)(?=        cx:)",
        lambda m: m[1]+"        frame_effects: &mut "+shell_batch_ty+",\n",
        src,
    )
    assert signatures > 0, path
    lines = src.splitlines(keepends=True)
    for index,line in enumerate(lines):
        if "render_ui_document_step(" in line:
            assert line.count(", cx)") == 1
            lines[index] = line.replace(", cx)", ", Some(frame_effects), cx)")
        if child_call.search(line) and "pub fn " not in line:
            assert line.count(", cx)") == 1
            owner = "&mut cursor.frame_effects" if "&mut cursor.child" in line else "frame_effects"
            lines[index] = line.replace(", cx)", ", "+owner+", cx)")
    src = "".join(lines)
    if path == shell:
        src = edit(src, "pub struct ShellChromeFrameCursor {", "pub struct ShellChromeFrameCursor {\n    pub frame_effects: "+shell_batch_ty+",")
        src = edit(src, "Self { phase: ShellChromeFramePhase::default(),", "Self { frame_effects: Default::default(), phase: ShellChromeFramePhase::default(),")
    put(path,src)

for path in r.rglob("🦀️.rs"):
    if path in targets or "🧪️tests" not in path.parts and "🧰️fixtures" not in path.parts and "🧿️ui-engine-tests" not in path.parts:
        continue
    live = path.read_text()
    if "render_ui_document_step(" not in live and not child_call.search(live):
        continue
    src = original(path)
    lines = src.splitlines(keepends=True)
    for idx,line in enumerate(lines):
        if "render_ui_document_step(" not in line and not child_call.search(line):
            continue
        argument = "None" if "render_ui_document_step(" in line else "&mut Default::default()"
        lines[idx], count = re.subn(r",\s*cx\)", ", "+argument+", cx)",line)
        assert count == 1, (path, idx+1, line)
    put(path,"".join(lines))

path = w/"🧠️app-runtime/🦀️.rs"
src = original(path)
line = next(line for line in src.splitlines() if "let complete=match" in line and "render_chrome_step(" in line)
src = edit(src, line, line+'''
                if cursor.chrome.frame_effects.failed() {
                    return FrameBuildBoundaryStep::Fault("retained scene frame effect admission failed");
                }''')
for owner in ("cursor", "partial"):
    indent = " "*20
    anchor = indent+"input_candidate: "+owner+".input_candidate.take(),"
    move = "std::mem::take(&mut "+("cursor.chrome" if owner == "cursor" else "partial")+".frame_effects)"
    src = edit(src,anchor,anchor+"\n"+indent+"frame_effects: "+move+",")
put(path,src)

path = w/"🧾️frame-build/🦀️.rs"
src = original(path, group)
candidate = "    pub input_candidate: Option<semio_renderer_wgpu_shell_input::PresentedInputCandidateWitness>,"
for name in ("AppFrameBuild", "AppFrameAfterChrome", "AppFramePresentation"):
    marker = "pub struct "+name+" {"
    a, remainder = src.split(marker,1)
    body, rest = remainder.split("\n}",1)
    src = a+marker+edit(body,candidate,candidate+"\n    pub frame_effects: "+batch_ty+",")+"\n}"+rest
part, remainder = src.split("impl FrameBuildCursor {",1)
remainder = edit(remainder, "        if let Some(draw) = self.previous_draw.as_mut() {", """        if !self.chrome.frame_effects.is_empty() {
            return frame_scene_effects_close_on_original(&mut self.chrome.frame_effects, cx);
        }
        if let Some(draw) = self.previous_draw.as_mut() {""")
remainder = edit(remainder, "        self.previous_draw.is_none()", "        self.chrome.frame_effects.is_empty() && self.previous_draw.is_none()")
src = part+"impl FrameBuildCursor {"+remainder
src = edit(src, "        if self.draw_rejected.is_some(){", """        if !self.frame_effects.is_empty() {
            return frame_scene_effects_close_on_original(&mut self.frame_effects, cx);
        }
        if self.draw_rejected.is_some(){""")
src = edit(src, "        self.resource_input.is_none() && self.input_candidate.is_none()", "        self.frame_effects.is_empty() && self.resource_input.is_none() && self.input_candidate.is_none()")
src = edit(src, "pub fn frame_receive_close(", """fn frame_scene_effects_close_on_original(
    owner: &mut semio_ui_wgpu_hosting::scene_slots::SceneFrameOutputBatch,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
    let quote = owner.next_close_demand();
    let demand = semio_framework_value::RetirementDemand {
        copy_bytes: quote.maximum_copy_bytes,
        capacity_bytes: quote.maximum_capacity_bytes,
        release_bytes: quote.maximum_release_bytes,
        depth: quote.maximum_depth,
    };
    frame_original_primitive_close(cx, demand, |grant| Ok(frame_scene_effects_close(owner, grant)))
}

fn frame_scene_effects_close(
    owner: &mut semio_ui_wgpu_hosting::scene_slots::SceneFrameOutputBatch,
    grant: RetainedCloneGrant,
) -> InteractiveJobCloseStep {
    match owner.close_step(grant) {
        Some(progress) => InteractiveJobCloseStep::Pending { progress },
        None => InteractiveJobCloseStep::Blocked,
    }
}

pub fn frame_receive_close(""")
src = edit(src, "            input_candidate,\n", "            input_candidate,\n            frame_effects,\n", 2)
put(path,src)

path = w/"🧾️frame-build/📋️frame-preparation/🦀️.rs"
src = original(path)
src = edit(src, candidate, candidate+"\n    pub frame_effects: "+batch_ty+",")
src = edit(src, "            input_candidate: self.input_candidate.take(),", "            input_candidate: self.input_candidate.take(),\n            frame_effects: std::mem::take(&mut self.frame_effects),")
src = edit(src, "        if self.job_rejected.is_some() { return frame_receive_close", """        if !self.frame_effects.is_empty() {
            return frame_scene_effects_close_on_original(&mut self.frame_effects, cx);
        }
        if self.job_rejected.is_some() { return frame_receive_close""")
src = edit(src, "        self.params.is_none() && self.admission.terminal_is_empty()", "        self.frame_effects.is_empty() && self.params.is_none() && self.admission.terminal_is_empty()")
marker = "impl AppFramePresentation {"
part, rest = src.split(marker,1)
rest = edit(rest, "        if let Some(packet) = self.packet.as_ref() {", """        if !self.frame_effects.is_empty() {
            return Ok(self.frame_effects.next_close_demand());
        }
        if let Some(packet) = self.packet.as_ref() {""")
rest = edit(rest, "        if self.input_candidate.is_none() && self.packet.is_none() && !self.engine_packets.terminal_is_empty() {", "        if self.input_candidate.is_none() && !self.frame_effects.is_empty() {\n            return frame_scene_effects_close_on_original(&mut self.frame_effects, cx);\n        }\n        if self.input_candidate.is_none() && self.packet.is_none() && !self.engine_packets.terminal_is_empty() {")
rest = edit(rest, "        if let Some(packet) = self.packet.as_mut() {", """        if !self.frame_effects.is_empty() {
            return Ok(frame_scene_effects_close(&mut self.frame_effects, grant));
        }
        if let Some(packet) = self.packet.as_mut() {""")
rest = edit(rest, "        self.packet.is_none() && self.input_candidate.is_none()", "        self.frame_effects.is_empty() && self.packet.is_none() && self.input_candidate.is_none()")
put(path,part+marker+rest)

path = w/"🖥️frame-presentation/🎬️present-step-inner/🦀️.rs"
src = original(path,present)
src = edit(src, "            AppPresentPhase::BeginGpu => {", """            AppPresentPhase::BeginGpu => {
                if !cursor.frame.frame_effects.is_empty() {
                    cursor.phase = AppPresentPhase::Aborted;
                    return Err("prepared frame scene effects require platform acceptance".to_owned());
                }""")
put(path,src)

for path, dependency, count in [
    (r/"🎯️targets/🧊️wgpu/🏃️app-runtime/🧪️tests/🦀️.rs", None, 2),
    (r/"🧪️tests/🔬️wgpu-frame-job-unit/🦀️.rs", None, 4),
]:
    src = original(path, dependency)
    if count == 4:
        with ZipFile(generated/(group+".zip")) as z:
            grouped = z.read("tree/"+str(path)).decode()
            dependencies[str(path)] = {"stage": group, "sha256": digest(grouped.encode()), "reconciled": True}
        start = grouped.index("#[test]\nfn gpu_group_bootstrap_grant_matches_declared_policy()")
        end = grouped.index("#[test]\nfn frame_build_close_debits_and_retires_an_active_draw_append()", start)
        marker = grouped[end:].splitlines(keepends=True)
        anchor = "".join(marker[:2])
        src = edit(src, anchor, grouped[start:end]+anchor)
        src = edit(src, "build.into_preparation()", "build.into_preparation(None)", 2)
        src = edit(src, "poll_runtime_on_original_caller(runtime,FrameBuildInputs::default(),generation,cx)", "poll_runtime_on_original_caller(runtime,FrameBuildInputs::default(),generation,None,cx)")
        src = edit(src, "poll_runtime_unit(&runtime,&inputs,generation,cx)", "poll_runtime_unit(&runtime,&inputs,generation,None,cx)")
    src, changed = re.subn(r"(?m)^(\s*)input_candidate: (.*),$", lambda m: m[0]+"\n"+m[1]+"frame_effects: Default::default(),",src)
    src, extra = re.subn(r"(input_candidate: (?:None|Some\(witness\)), )(?!\n)", r"\1frame_effects: Default::default(), ", src)
    assert changed+extra == count, (path, changed, extra)
    put(path,src)

name = "wgpu-mounted-scene-transport-dec13"
manifest = {
    "version": 1, "id": name, "lane": "agent",
    "title": "Transfer Mounted Scene Effects Across The Shell Frame",
    "bases": bases, "dependencies": dependencies,
}
assert output.keys() == bases.keys()
with ZipFile(generated/(name+".zip"),"w",ZIP_DEFLATED) as z:
    z.writestr("stage.json",json.dumps(manifest,ensure_ascii=False,indent=2))
    for k,data in sorted(output.items()):
        z.writestr("tree/"+k,data)
print(len(output), digest((generated/(name+".zip")).read_bytes()))
