"""🚚️ Third step after cold-publication-grant.py and retirement-payable-quotes.py: `selected_demand` quotes the requested body in full again,
so a caller that funds exactly that quote releases whole slices. Only the admission checks ask for the payable quote. The cold drivers
grant one release page, a grant of at least one page asks for no quote at all.
Usage: python3 retirement-bulk-quotes.py [--check] [tree ...]. Every anchor must occur exactly once, else nothing is written."""
import pathlib
import sys
import types

here = pathlib.Path(__file__).resolve().parent
arguments = sys.argv[1:]
second = types.ModuleType("second")
second.__file__ = str(here / "retirement-payable-quotes.py")
saved, sys.argv = sys.argv, sys.argv[:1]
exec(compile((here / "retirement-payable-quotes.py").read_text().split("\ntrees = [")[0], "retirement-payable-quotes.py", "exec"), second.__dict__)
sys.argv = saved
first = second.first

CLOSE_HOST = first.HOST + "/🏁️host-close/🦀️.rs"
CLOSE_SESSION = first.HOST + "/⏱️eval-session/🏁️close-and-retirement/🦀️.rs"

HELPER = """/// 🪜️ The body a step takes: the given one, or the largest halving of it whose release quote the grant covers. A grant of one
/// release page covers every slice and asks for no quote; otherwise a covered body asks once and an uncovered one
/// logarithmically often. A grant funded from the body-less quote, which names the smallest slice, is so always payable.
pub fn admitted_retirement_body<E>(grant:RetainedCloneGrant,body:usize,quote:impl Fn(usize)->Result<crate::RetirementDemand,E>)->usize{
    if grant.maximum_release_bytes>=COLD_RELEASE_CEILING_BYTES{return body}
    let mut next=body;
    loop{
        match quote(next){
            Ok(demand) if demand.release_bytes<=grant.maximum_release_bytes=>return next,
            _ if next==0=>return body,
            _=>next/=2,
        }
    }
}

/// 🔎️ The demand an admission check holds against a turn grant: that of the body the step will take under it.
pub fn payable_retirement_demand<E>(grant:RetainedCloneGrant,body:usize,quote:impl Fn(usize)->Result<crate::RetirementDemand,E>)->Result<crate::RetirementDemand,E>{
    quote(admitted_retirement_body(grant,body,&quote))
}

"""

LAW = """/// 🚚️ A collection retires in full slices under a large grant and element by element under a grant funded from the body-less
/// quote, never stalling, and finding the body costs no quote, one quote or logarithmically many.
#[test]
fn original_controlled_release_grant_bounds_the_slice_and_never_stalls(){
 use semio_framework_value_retirement::retirement::{admitted_retirement_body,COLD_RELEASE_CEILING_BYTES,COLD_SLICE_ELEMENTS};
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🎮️controlled/🧪️tests/🧫️fixtures/🪜️body-less-quote.json")).unwrap();
 let number=|key:&str|law[key].as_u64().unwrap() as usize;
 let(elements,capacity,body)=(number("elements"),number("capacityBytes"),number("bodyBytes"));
 let slice=((body-size_of::<usize>())/size_of::<String>()).min(COLD_SLICE_ELEMENTS);
 let build=||ControlledRetirement::new((0..elements).map(|_|String::with_capacity(capacity)).collect::<Vec<String>>()).map_err(|(error,_)|error).unwrap();
 let turn=|owner:&mut ControlledRetirement<Vec<String>>,release:usize|{
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body,maximum_capacity_bytes:owner.next_capacity_byte_demand(body).unwrap(),maximum_release_bytes:release,maximum_depth:owner.next_depth_demand().unwrap()};
  let(outcome,heap)=drove(grant,|effect|owner.step(body,effect));
  let progress=outcome.result.unwrap().progress();
  assert!(progress.fits(grant));assert_ne!(progress,RetainedCloneProgress::default(),"a covered grant never stalls");assert_eq!(progress.released_bytes,heap.1);
 };
 let mut owner=build();let mut turns=0;
 while !owner.terminal_is_empty(){turns+=1;assert!(turns<=elements.div_ceil(slice)+8,"a large grant releases whole slices");turn(&mut owner,1<<20);}
 let mut owner=build();let mut turns=0;
 while !owner.terminal_is_empty(){turns+=1;assert!(turns<=elements+16,"a one-element grant still finishes");let release=owner.next_release_byte_demand().unwrap();turn(&mut owner,release);}
 assert!(turns>=elements);
 let mut owner=build();
 while owner.next_demand(body).unwrap().release_bytes==0{turn(&mut owner,1<<20);}
 let full=owner.next_demand(body).unwrap().release_bytes;let least=owner.next_release_byte_demand().unwrap();
 assert!(least<full&&full<COLD_RELEASE_CEILING_BYTES);
 for(release,most)in[(COLD_RELEASE_CEILING_BYTES,0),(full,1),(least,body.ilog2() as usize+2)]{
  let quotes=std::cell::Cell::new(0);
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body,maximum_capacity_bytes:0,maximum_release_bytes:release,maximum_depth:64};
  admitted_retirement_body(grant,body,|body|{quotes.set(quotes.get()+1);owner.next_demand(body)});
  assert!(quotes.get()<=most,"{} quotes under a release grant of {release}",quotes.get());
 }
 while !owner.terminal_is_empty(){turn(&mut owner,1<<20);}
}

/// ✂️ A full page is detached and released in separate page-sized turns."""


def between(text, start, end, replacement, path):
    if text.count(start) != 1 or text.count(end) != 1 or text.index(start) > text.index(end):
        raise SystemExit(f"{path}: the region from {start[:60]!r} changed its shape")
    return text[: text.index(start)] + replacement + text[text.index(end) :]


def reverse(relative):
    return [(new, old) for old, new in second.EDITS[relative]]


DEMAND = "let demand=self.close_demands(grant.maximum_copy_bytes)?;"
PAYABLE = "let demand=semio_framework_value::retirement::payable_retirement_demand(grant,grant.maximum_copy_bytes,|body|self.close_demands(body))?;"
EDITS = {
    second.CONTROLLED: reverse(second.CONTROLLED),
    second.FRONTIER_PACKAGE: [("{admitted_retirement_body,", "{admitted_retirement_body,payable_retirement_demand,")],
    second.RETIREMENT: [("{admitted_retirement_body,", "{admitted_retirement_body,payable_retirement_demand,")],
    CLOSE_HOST: [(DEMAND, PAYABLE)],
    CLOSE_SESSION: [(DEMAND, PAYABLE)],
    first.MODEL: [("maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth})}",
                   "maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes.max(semio_framework_value::retirement::COLD_RELEASE_CEILING_BYTES),maximum_depth:demand.depth})}")],
}
REGIONS = {
    second.FRONTIER: ("/// 🪜️ The body a step takes", "pub enum RetirementStep {", HELPER),
    second.LAWS: ("/// 🪜️ A grant funded from the body-less release quote", "/// ✂️ A full page is detached and released in separate page-sized turns.",
                  LAW[: LAW.index("/// ✂️")]),
}


def planned(tree):
    """🧾️ Every new file text of one tree, failing before any write."""
    out = {}
    for relative, edits in EDITS.items():
        path = tree / relative
        text = path.read_text()
        for old, new in edits:
            if text.count(old) != 1:
                raise SystemExit(f"{path}: anchor {old[:90]!r} occurs {text.count(old)} times")
            text = text.replace(old, new)
        out[path] = text
    for relative, (start, end, replacement) in REGIONS.items():
        path = tree / relative
        out[path] = between(out.get(path) or path.read_text(), start, end, replacement, path)
    fixture = tree / second.FIXTURE
    if not fixture.exists():
        raise SystemExit(f"{fixture}: missing, run retirement-payable-quotes.py first")
    out[fixture] = '{\n  "elements": 10000,\n  "capacityBytes": 64,\n  "bodyBytes": 4096\n}\n'
    return out


trees = [argument for argument in arguments if argument != "--check"]
plans = [planned(pathlib.Path(tree)) for tree in (trees or first.TREES)]
if "--check" not in arguments:
    for plan in plans:
        for path, text in plan.items():
            path.write_text(text)
print(f"{'checked' if '--check' in arguments else 'applied'} {sum(len(plan) for plan in plans)} files in {len(plans)} trees")
