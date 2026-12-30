"""🪜️ Cold flow retirement grants are quoted at the body they step with, and a refusal is a typed error instead of a guest panic or a silent spin.
Usage: python3 cold-publication-grant.py [--check] [tree ...]   (default trees: release27, import27, live). Every anchor must occur exactly once in every tree, else nothing is written."""
import pathlib
import sys

HOME = pathlib.Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
FLOW = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow"
HOST = FLOW + "/🖥️host"
SUBSET = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/{}/🏅️standards/🔖️1/🪆️subsets/✳️any"
TWO = SUBSET.format("🌀️generation2d")
THREE = SUBSET.format("🧊️generation3d")
MODEL = HOST + "/🧱️flow-host-model/🦀️.rs"
PUBLICATION = HOST + "/✏️host-authoring/📊️evaluation-baseline-and-publication/🦀️.rs"
TICK = HOST + "/⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs"
STATE = HOST + "/🧾️eval-session-state/🦀️.rs"
RETENTION = HOST + "/⏱️eval-session/🧩️extension-generation-and-preview-retention/🦀️.rs"
LAWS = HOST + "/🧪️tests/🔬️unit/🌊️evaluation-and-baseline-laws/🦀️.rs"
PREVIEW_2D = TWO + "/🧵️preview-eval/🦀️.rs"
PREVIEW_3D = THREE + "/🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs"
CARGO = TWO + "/🚪️io/📦️packages/🦀️rust/Cargo.toml"
LAW = TWO + "/🚪️io/🧪️tests/📚️every-example/🦀️.rs"

HELPERS = """/// 🪜️ The largest body, halving from the granted copy, whose quote the grant admits, so that a quote taken without a body stays payable instead of being refused for ever.
pub fn admitted_retirement_body(grant:semio_framework_value::RetainedCloneGrant,quote:impl Fn(usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>)->Result<usize,semio_framework_value::ValueError>{
 let mut body=grant.maximum_copy_bytes;
 while body!=0&&!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,quote(body)?){body/=2;}
 Ok(body)
}
/// 📈️ A cold step's grant, quoted at the body it steps with and grown until that body covers its own copy quote.
pub fn cold_step_grant(quote:impl Fn(usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>)->Result<semio_framework_value::RetainedCloneGrant,semio_framework_value::ValueError>{
 let mut body=4096;
 for _ in 0..8{
  let demand=quote(body)?;
  if demand.copy_bytes<=body{return Ok(semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth})}
  body=demand.copy_bytes;
 }
 Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"cold flow step quote outgrows every grant"))
}
/// 🚫️ The typed refusal of a cold step that its own quote cannot move.
pub fn cold_step_refused()->semio_framework_value::ValueError{semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"cold flow step made no progress under its own quote")}
/// 🧮️ Consecutive cold turns without progress before the typed refusal.
pub const COLD_IDLE_TURNS:u32=1024;
"""

DRAIN = """    /// 🧊️ Drives the host's pending publication to its end, each turn under a grant quoted at the body it steps with.
    fn drain_publication_cold(host:&mut FlowHost)->Result<(),ValueError>{
        let mut idle=0;
        while !host.baseline_publication_terminal_is_empty(){
            let grant=cold_step_grant(|body|host.next_baseline_publication_demands(body))?;
            let step=crate::cold_effect(grant,|effect|host.baseline_publication_step(effect))?.ok_or_else(cold_step_refused)??;
            idle=if step.progress()==RetainedCloneProgress::default(){idle+1}else{0};
            if idle>COLD_IDLE_TURNS{return Err(cold_step_refused())}
        }
        Ok(())
    }

    /// 🧊️ Settles the displaced session owners, adopts the converged baseline and retains its preview membership.
    fn adopt_converged_baseline_cold(&mut self,host:&mut FlowHost)->Result<(),ValueError>{
        let mut idle=0;
        while !self.state.retirement.terminal_is_empty(){
            let grant=cold_step_grant(|body|self.state.retirement.demands(body))?;
            let retirement=&mut self.state.retirement;
            let poll=crate::cold_effect(grant,|effect|retirement.step(grant.maximum_copy_bytes,effect))?.ok_or_else(cold_step_refused)?;
            idle=if poll_close_step(poll)?.progress()==RetainedCloneProgress::default(){idle+1}else{0};
            if idle>COLD_IDLE_TURNS{return Err(cold_step_refused())}
        }
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
        crate::cold_effect(grant,|effect|self.capture_baseline_from(host,effect))?.ok_or_else(cold_step_refused)??.ok_or_else(cold_step_refused)?;
        if self.baseline_capture_terminal_is_empty(){return Ok(())}
        self.begin_retain_preview_meshes(Vec::new()).unwrap_or_else(|_|unreachable!("cold session membership starts after its admitted capture"));
        let mut idle=0;
        while !self.preview_retention_terminal_is_empty(){
            let grant=cold_step_grant(|body|self.next_preview_retention_demands(body))?;
            let step=crate::cold_effect(grant,|effect|self.retain_preview_meshes_step(effect))?.ok_or_else(cold_step_refused)??;
            idle=if step.progress()==RetainedCloneProgress::default(){idle+1}else{0};
            if idle>COLD_IDLE_TURNS{return Err(cold_step_refused())}
        }
        Ok(())
    }

"""

TEST = '''//! 📚️ Every bundled example survives the preview's cold evaluation ticks, first while its drawing nodes wait for the
//! extension and then with the extension linked in. The example roster is the language-neutral parameter list.

use semio_framework_value::RetainedCloneGrant;
use semio_os_flow::FlowEvalSession;
use semio_s_artifact_procedural_2d_model::{close_host, host_with_session};

const ROSTER: &str = include_str!("../../../📚️examples/🧪️tests/🧫️fixtures/📚️roster.json");

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4_096 }
}

fn close_session(session: &mut FlowEvalSession) {
    session.begin_close();
    while !session.terminal_is_empty() {
        let copy = session.next_close_copy_byte_demand().expect("session copy demand");
        let grant = RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: copy,
            maximum_capacity_bytes: session.next_close_capacity_byte_demand(copy).expect("session capacity demand"),
            maximum_release_bytes: session.next_close_release_byte_demand().expect("session release demand"),
            maximum_depth: session.next_close_depth_demand().expect("session depth demand").max(1),
        };
        session.close_step_cold(grant).expect("session close");
    }
}

fn tick_every_example(phase: &str) -> usize {
    let roster: serde_json::Value = serde_json::from_str(ROSTER).expect("example roster");
    let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../📚️examples");
    let mut waiting = 0;
    for example in roster["examples"].as_array().expect("examples") {
        let id = example["id"].as_str().expect("example id");
        let path = examples.join(example["directory"].as_str().expect("example directory")).join("🖼️assets/🗣️.dsl.semio");
        let text = std::fs::read_to_string(&path).expect("example asset");
        let snapshot = semio_s_artifact_procedural_2d_io_text::snapshot::parse_dsl(&text).expect("example dsl parses");
        let mut session = FlowEvalSession::new();
        for round in 0..3 {
            let mut host = host_with_session(&snapshot.host_snapshot, &session, grant()).unwrap_or_else(|(error, _)| panic!("{phase} {id} round {round}: {error}"));
            let ticked = session.tick_cold_with_paint_change(&mut host, None, |_| {});
            waiting += host.take_pending_extension_evals().len();
            close_host(host).expect("host close");
            ticked.unwrap_or_else(|error| panic!("{phase} {id} round {round}: {error}"));
        }
        close_session(&mut session);
        snapshot.retire_cold();
    }
    waiting
}

#[test]
fn every_example_ticks_without_a_refused_retirement() {
    semio_os_flow::install_flow_extension_manifest("flow-extension-draw", &semio_s_plugin_flow_draw::extension_manifest_json()).expect("draw extension admission");
    assert!(tick_every_example("waiting") > 0, "the drawing nodes must wait for their extension, as they do in the guest");
    semio_os_flow::register_linked_flow_extension_installer("draw", semio_s_plugin_flow_draw::register);
    tick_every_example("linked");
}
'''

EDITS = {
    MODEL: [("/// 🧊️ Runs one owner-less cold close step", HELPERS + "/// 🧊️ Runs one owner-less cold close step")],
    PUBLICATION: [
        ("return Ok(RetirementDemand{copy_bytes:owner.next_copy_byte_demand()?,capacity_bytes:owner.next_capacity_byte_demand(copy)?,release_bytes:owner.next_release_byte_demand()?,depth:owner.next_depth_demand()?})}",
         "return owner.next_demand(copy)}"),
        ("let demand=self.next_baseline_publication_demands(grant.maximum_copy_bytes)?;",
         "let body=admitted_retirement_body(grant,|body|self.next_baseline_publication_demands(body))?;let demand=self.next_baseline_publication_demands(body)?;"),
        ("let poll=owner.step(grant.maximum_copy_bytes,effect);self.baseline_publication_progress", "let poll=owner.step(body,effect);self.baseline_publication_progress"),
    ],
    TICK: [
        ("""    ) -> bool {
        self.tick_cold_preview_with_seeds(host, turn_started_us, true, project).0""",
         """    ) -> Result<bool, ValueError> {
        Ok(self.tick_cold_preview_with_seeds(host, turn_started_us, true, project)?.0)"""),
        ("""    ) -> bool {
        self.tick_cold_preview_with_seeds(host, turn_started_us, false, project).0""",
         """    ) -> Result<bool, ValueError> {
        Ok(self.tick_cold_preview_with_seeds(host, turn_started_us, false, project)?.0)"""),
        ("self.tick_cold_with_seeds(host, turn_started_us, |_| {})", 'self.tick_cold_with_seeds(host, turn_started_us, |_| {}).expect("cold flow evaluation")'),
        ("""    ) -> (bool, bool) {
        self.state.scene_eval_paired=false;""",
         """    ) -> Result<(bool, bool), ValueError> {
        self.state.scene_eval_paired=false;"""),
        ("""        project: impl FnOnce(&mut std::collections::HashMap<String, neural_engine::Dictionary>),
    ) -> (bool, bool) {
        let levels""",
         """        project: impl FnOnce(&mut std::collections::HashMap<String, neural_engine::Dictionary>),
    ) -> Result<(bool, bool), ValueError> {
        let levels"""),
        ("""        (self.tick_scheduled, changed)
    }""", """        Ok((self.tick_scheduled, changed))
    }"""),
        ("    fn tick_cold_preview_with_seeds(", DRAIN + "    fn tick_cold_preview_with_seeds("),
    ],
    STATE: [
        ("""        if let Some(owner)=self.root.as_ref(){return Ok(RetirementDemand{copy_bytes:owner.next_copy_byte_demand()?,capacity_bytes:owner.next_capacity_byte_demand(copy)?,release_bytes:owner.next_release_byte_demand()?,depth:owner.next_depth_demand()?})}
        Ok(RetirementDemand{copy_bytes:self.owners.next_copy_byte_demand()?,capacity_bytes:self.owners.next_capacity_byte_demand(copy)?,release_bytes:self.owners.next_release_byte_demand()?,depth:self.owners.next_depth_demand()?})""",
         """        self.root.as_ref().map_or_else(||self.owners.next_demand(copy),|owner|owner.next_demand(copy))"""),
        ("""        self.progress=Default::default();
        let Some(owner)=self.root.as_mut()else{""",
         """        self.progress=Default::default();
        let body=admitted_retirement_body(RetainedCloneGrant{maximum_copy_bytes:body,..effect.grant()},|body|self.demands(body)).unwrap_or(body);
        let Some(owner)=self.root.as_mut()else{"""),
        ('let copy=4096.max(owner.next_copy_byte_demand().expect("cold session source copy"));let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).expect("cold session source capacity"),maximum_release_bytes:owner.next_release_byte_demand().expect("cold session source release"),maximum_depth:owner.next_depth_demand().expect("cold session source depth")};',
         'let grant=cold_step_grant(|body|owner.next_demand(body)).expect("cold session source quote");'),
        ('turn.with_effect(|effect|owner.step(copy,effect)).expect("cold session source effect");', 'turn.with_effect(|effect|owner.step(grant.maximum_copy_bytes,effect)).expect("cold session source effect");'),
    ],
    RETENTION: [
        ("return Ok(RetirementDemand{copy_bytes:removed.next_copy_byte_demand()?,capacity_bytes:removed.next_capacity_byte_demand(copy)?,release_bytes:removed.next_release_byte_demand()?,depth:removed.next_depth_demand()?})}",
         "return removed.next_demand(copy)}"),
        ("let demand=self.next_preview_retention_demands(grant.maximum_copy_bytes)?;",
         "let body=admitted_retirement_body(grant,|body|self.next_preview_retention_demands(body))?;let demand=self.next_preview_retention_demands(body)?;"),
        ("let poll=removed.step(grant.maximum_copy_bytes,effect);", "let poll=removed.step(body,effect);"),
    ],
    LAWS: [("session.tick_cold_with_paint_change(&mut host, None, |_| {});", 'session.tick_cold_with_paint_change(&mut host, None, |_| {}).expect("cold paint tick");')],
    PREVIEW_2D: [("    let (more, changed) = session.tick_cold_with_paint_change(&mut host, None, project);\n",
                  """    let (more, changed) = match session.tick_cold_with_paint_change(&mut host, None, project) {
        Ok(ticked) => ticked,
        Err(error) => {
            semio_s_artifact_procedural_2d_model::close_host(host)?;
            return Err(error);
        }
    };
""")],
    PREVIEW_3D: [("""    semio_s_artifact_procedural_3d_model::close_host(host)?;
    let outcome = finish_tick(""",
                  """    semio_s_artifact_procedural_3d_model::close_host(host)?;
    let more = more?;
    let outcome = finish_tick(""")],
    CARGO: [('[[test]]\nname = "edited-svg"', '[[test]]\nname = "every-example"\npath = "../../🧪️tests/📚️every-example/🦀️.rs"\n\n[[test]]\nname = "edited-svg"')],
}


def cold_loops(text, name):
    """✂️ Replaces the three unchecked cold loops between their fixed first and last lines."""
    lines = text.split("\n")

    def only(prefix):
        found = [index for index, line in enumerate(lines) if line.startswith(prefix)]
        if len(found) != 1:
            raise SystemExit(f"{name}: anchor {prefix!r} occurs {len(found)} times")
        return found[0]

    publication = only("        while !host.baseline_publication_terminal_is_empty(){let demand=host.next_baseline_publication_demands(4096)")
    lines[publication] = "        Self::drain_publication_cold(host)?;"
    start = only("            while !self.state.retirement.terminal_is_empty(){let d=self.state.retirement.demands(4096)") - 1
    end = only("        let previous_fallback = previous.as_ref()")
    if lines[start] != "        if remaining.is_empty() {" or lines[end - 1] != "        }":
        raise SystemExit(f"{name}: the converged block changed its shape")
    lines[start:end] = [
        "        if remaining.is_empty() {",
        "            if let Err(error) = self.adopt_converged_baseline_cold(host) {",
        "                if let Some(previous) = previous { retire_session_collection_cold(SessionCollectionOwner::SourceLease(previous)); }",
        "                return Err(error);",
        "            }",
        "        }",
    ]
    return "\n".join(lines)


def planned(tree):
    """🧾️ Every new file text of one tree, failing before any write."""
    out = {}
    for relative, edits in EDITS.items():
        path = tree / relative
        text = path.read_text()
        if relative == TICK:
            text = cold_loops(text, str(path))
        for old, new in edits:
            count = text.count(old)
            if count != 1:
                raise SystemExit(f"{path}: anchor {old[:90]!r} occurs {count} times")
            text = text.replace(old, new)
        out[path] = text
    law = tree / LAW
    if law.exists() and law.read_text() != TEST:
        raise SystemExit(f"{law}: already exists with other content")
    out[law] = TEST
    return out


arguments = [argument for argument in sys.argv[1:] if argument != "--check"]
plans = [planned(pathlib.Path(tree)) for tree in (arguments or TREES)]
if "--check" not in sys.argv:
    for plan in plans:
        for path, text in plan.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
print(f"{'checked' if '--check' in sys.argv else 'applied'} {sum(len(plan) for plan in plans)} files in {len(plans)} trees")
