"""🪜️ Second step after cold-publication-grant.py: the class is fixed where the step happens. A retirement step whose grant covers only the
body-less quote shrinks its slice instead of refusing for ever, so the flow-only quote edits of step one are taken back. Also parks a refused
session source instead of panicking and gives the 2D preview refusal an English and German notice.
Usage: python3 retirement-payable-quotes.py [--check] [tree ...]. Every anchor must occur exactly once, else nothing is written."""
import pathlib
import sys
import types

here = pathlib.Path(__file__).resolve().parent
arguments = sys.argv[1:]
first = types.ModuleType("first")
exec(compile((here / "cold-publication-grant.py").read_text().split("\narguments = [")[0], "cold-publication-grant.py", "exec"), first.__dict__)

VALUE = "🧰️framework/🔨️modules/🌱️value/♻️retirement"
FRONTIER = VALUE + "/🛤️frontier/🦀️.rs"
FRONTIER_PACKAGE = VALUE + "/🛤️frontier/📦️packages/🦀️rust/🦀️.rs"
CORE = VALUE + "/🛤️frontier/🎮️core/🦀️.rs"
RETIREMENT = VALUE + "/🦀️.rs"
QUEUE = VALUE + "/📋️queue/🦀️.rs"
CONTROLLED = VALUE + "/🎮️controlled/🦀️.rs"
LAWS = VALUE + "/🎮️controlled/🧪️tests/🦀️.rs"
FIXTURE = VALUE + "/🎮️controlled/🧪️tests/🧫️fixtures/🪜️body-less-quote.json"
RUN_2D = first.TWO + "/🧵️preview-eval/⏯️tool-run/🦀️.rs"
TICK_2D = first.TWO + "/✏️editor/🎮️commands/⏱️flow-eval-tick/🦀️.rs"
WORK_2D = first.TWO + "/👁️viewer/🌐️flow-eval/👷️work.rs"

HELPER = """/// 🪜️ The body a step takes: the given one, or the largest halving of it whose release quote the grant covers. A grant funded
/// from the body-less quote, which names the smallest slice, is so always payable.
pub fn admitted_retirement_body<E>(grant:RetainedCloneGrant,body:usize,quote:impl Fn(usize)->Result<crate::RetirementDemand,E>)->usize{
    let mut next=body;
    loop{
        match quote(next){
            Ok(demand) if demand.release_bytes<=grant.maximum_release_bytes=>return next,
            _ if next==0=>return body,
            _=>next/=2,
        }
    }
}

"""

PARKED = """thread_local!{static PARKED_SESSION_SOURCES:std::cell::RefCell<Vec<ControlledRetirement<SessionCollectionOwner>>>=const{std::cell::RefCell::new(Vec::new())};}

/// 🅿️ Retires a session source cold. A refused close keeps its live custody parked on this thread for the next close.
pub(super) fn retire_session_collection_cold(value:SessionCollectionOwner){
 let mut pending=PARKED_SESSION_SOURCES.with(|parked|std::mem::take(&mut*parked.borrow_mut()));
 pending.push(ControlledRetirement::retain(value));
 for mut owner in pending{
  if drain_session_source_cold(&mut owner).is_err(){
   semio_framework_job::register_law_reset("flow-session-source-parked",discard_parked_session_sources);
   PARKED_SESSION_SOURCES.with(|parked|parked.borrow_mut().push(owner));
  }
 }
}
/// 🧊️ Drives one session source to its end; a refusal is returned with the source still owned by the caller.
fn drain_session_source_cold(owner:&mut ControlledRetirement<SessionCollectionOwner>)->Result<(),ValueError>{
 let mut idle=0;
 for _ in 0..FLOW_EVAL_SESSION_COLD_CLOSE_STEPS{
  if owner.terminal_is_empty(){return Ok(())}
  let grant=cold_step_grant(|body|owner.next_demand(body))?;
  let mut turn=semio_framework_job::OriginalRetirementPump::new().turn(1<<16,u64::MAX,||Some(0),grant)?;
  let(poll,_)=turn.with_effect(|effect|owner.step(grant.maximum_copy_bytes,effect))?.ok_or_else(cold_step_refused)?;
  idle=if poll_close_step(poll)?.progress()==RetainedCloneProgress::default(){idle+1}else{0};
  if idle>COLD_IDLE_TURNS{break}
 }
 if owner.terminal_is_empty(){Ok(())}else{Err(cold_step_refused())}
}
/// 🧼️ Forgets the parked session sources and returns how many; only a law's hygiene guard calls it.
fn discard_parked_session_sources()->usize{
 let pending=PARKED_SESSION_SOURCES.with(|parked|std::mem::take(&mut*parked.borrow_mut()));
 let count=pending.len();
 pending.into_iter().for_each(std::mem::forget);
 count
}
"""

LAW = """/// 🪜️ A grant funded from the body-less release quote is honoured at a larger step body: the step shrinks its slice.
#[test]
fn original_controlled_body_less_release_quote_is_payable_at_a_larger_step_body(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🎮️controlled/🧪️tests/🧫️fixtures/🪜️body-less-quote.json")).unwrap();
 let number=|key:&str|law[key].as_u64().unwrap() as usize;
 let texts=(0..number("elements")).map(|_|String::with_capacity(number("capacityBytes"))).collect::<Vec<String>>();
 let body=number("bodyBytes");
 let mut owner=ControlledRetirement::new(texts).map_err(|(error,_)|error).unwrap();
 let(mut turns,mut released)=(0,0);
 while !owner.terminal_is_empty(){
  turns+=1;assert!(turns<4096);
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body,maximum_capacity_bytes:owner.next_capacity_byte_demand(body).unwrap(),maximum_release_bytes:owner.next_release_byte_demand().unwrap(),maximum_depth:owner.next_depth_demand().unwrap()};
  let(outcome,heap)=drove(grant,|effect|owner.step(body,effect));
  let progress=outcome.result.unwrap().progress();
  assert!(progress.fits(grant));assert_ne!(progress,RetainedCloneProgress::default(),"a body-less quote is never refused");
  assert_eq!(progress.released_bytes,heap.1);released+=heap.1;
 }
 assert!(released>=number("elements")*number("capacityBytes"));
}

/// ✂️ A full page is detached and released in separate page-sized turns."""


def reverse(relative):
    return [(new, old) for old, new in first.EDITS[relative]]


EDITS = {
    FRONTIER: [("pub enum RetirementStep {", HELPER + "pub enum RetirementStep {")],
    FRONTIER_PACKAGE: [("pub use cursor::{COLD_RELEASE_CEILING_BYTES,", "pub use cursor::{admitted_retirement_body,COLD_RELEASE_CEILING_BYTES,")],
    RETIREMENT: [("pub use semio_framework_value_retirement_frontier::{COLD_RELEASE_CEILING_BYTES,", "pub use semio_framework_value_retirement_frontier::{admitted_retirement_body,COLD_RELEASE_CEILING_BYTES,")],
    CORE: [("->crate::OriginalRetirementPoll{self.step_with(owner,body,effect,&mut |cursor,effect,reply,_selected,_work|{let before",
            "->crate::OriginalRetirementPoll{let body=crate::cursor::admitted_retirement_body(effect.grant(),body,|body|self.next_demand(&*owner,body));self.step_with(owner,body,effect,&mut |cursor,effect,reply,_selected,_work|{let before")],
    QUEUE: [("->OriginalRetirementPoll{self.step_with(body,effect,|owner,effect|semio_framework_value_retirement::close_owner(owner,body,effect))}",
             "->OriginalRetirementPoll{let body=semio_framework_value_retirement::retirement::admitted_retirement_body(effect.grant(),body,|body|self.next_demand(body));self.step_with(body,effect,|owner,effect|semio_framework_value_retirement::close_owner(owner,body,effect))}")],
    CONTROLLED: [("pub fn selected_demand(&self,body:usize)->Result<crate::RetirementDemand,ValueError>{self.next_demand(body)}",
                  "pub fn selected_demand(&self,body:usize)->Result<crate::RetirementDemand,ValueError>{let mut demand=self.next_demand(body)?;if demand.release_bytes!=0{if let Ok(smallest)=self.next_demand(0){demand.release_bytes=smallest.release_bytes;}}Ok(demand)}")],
    LAWS: [("/// ✂️ A full page is detached and released in separate page-sized turns.", LAW)],
    first.MODEL: [(first.HELPERS[:first.HELPERS.index("/// 📈️")], "")],
    first.PUBLICATION: reverse(first.PUBLICATION),
    first.RETENTION: reverse(first.RETENTION),
    first.STATE: reverse(first.STATE)[:2],
    RUN_2D: [
        ("LazyLock<[(&str, LocalizedLabel); 2]>", "LazyLock<[(&str, LocalizedLabel); 3]>"),
        ('            (PREVIEW_EVAL_OPERATOR_FAULT, LocalizedLabel::native(',
         '            (PREVIEW_EVAL_REFUSED, LocalizedLabel::native("The preview could not be computed. Change the graph to try again.", "Die Vorschau konnte nicht berechnet werden. Ändern Sie den Graphen, um es erneut zu versuchen.")),\n            (PREVIEW_EVAL_OPERATOR_FAULT, LocalizedLabel::native('),
        ("fn preview_eval_session_closing() -> Fault {",
         """/// 🚫️ The refusal code of a preview evaluation hop that the engine could not carry out.
pub const PREVIEW_EVAL_REFUSED: &str = "generation2d.preview.refused";

/// 🧯️ The refusal of an evaluation hop, shown through its localized notice; the engine's own words stay the fault message.
pub fn preview_eval_refused(message: &str) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(PREVIEW_EVAL_REFUSED), message)
}

fn preview_eval_session_closing() -> Fault {"""),
    ],
    TICK_2D: [
        ("retained_grant).map_err(|error| Fault::from(error.to_string()))?,", "retained_grant).map_err(|error| preview_eval::preview_eval_refused(&error.to_string()))?,"),
        ("outcome.map_err(|error| Fault::from(error.to_string()))?", "outcome.map_err(|error| preview_eval::preview_eval_refused(&error.to_string()))?"),
    ],
    WORK_2D: [("                let result = result?;\n                let provisional", "                let result = result.map_err(|error| preview::preview_eval_refused(&error.to_string()))?;\n                let provisional")],
}


def planned(tree):
    """🧾️ Every new file text of one tree, failing before any write."""
    out = {}
    for relative, edits in EDITS.items():
        path = tree / relative
        text = path.read_text()
        for old, new in edits:
            count = text.count(old)
            if count != 1:
                raise SystemExit(f"{path}: anchor {old[:90]!r} occurs {count} times")
            text = text.replace(old, new)
        if relative == first.STATE:
            start = "pub(super) fn retire_session_collection_cold(value:SessionCollectionOwner){"
            end = "/// 🧊️ Closes an original diagnostic reply"
            if text.count(start) != 1 or text.count(end) != 1:
                raise SystemExit(f"{path}: the cold session retirement changed its shape")
            text = text[: text.index(start)] + PARKED + text[text.index(end):]
        out[path] = text
    fixture = tree / FIXTURE
    if fixture.exists():
        raise SystemExit(f"{fixture}: already exists")
    out[fixture] = '{\n  "elements": 40,\n  "capacityBytes": 64,\n  "bodyBytes": 4096\n}\n'
    return out


trees = [argument for argument in arguments if argument != "--check"]
plans = [planned(pathlib.Path(tree)) for tree in (trees or first.TREES)]
if "--check" not in arguments:
    for plan in plans:
        for path, text in plan.items():
            path.write_text(text)
print(f"{'checked' if '--check' in arguments else 'applied'} {sum(len(plan) for plan in plans)} files in {len(plans)} trees")
