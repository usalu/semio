# 🎟️ Applies the turn-capacity bound and its 32-bit law to a tree (live, or ~/.rb/rm under build.lock). Usage: python3 <this file> <tree root>
import pathlib,json,sys,collections
root=pathlib.Path(sys.argv[1]); R=root/"🧰️framework/🔨️modules/🌱️value/🫴️receiving"
(R/"🎟️turn/🦀️.rs").write_text('''//! 🎟️ A retained turn intersects independent whole-owner authority before cumulative arithmetic.
use crate::{ValueError,ValueRefusalKind};
pub fn maximum(owned:usize,capacity:usize,whole:Option<usize>)->Result<usize,ValueError>{maximum_in(isize::MAX as usize,owned,capacity,whole)}
/// 🧮️ The cumulative allocation bound of one turn inside an address space of `space` bytes: the turn's capacity is an allowance, so it is cut to what the whole maximum and the address space still hold; only ownership already above them is refused.
pub fn maximum_in(space:usize,owned:usize,capacity:usize,whole:Option<usize>)->Result<usize,ValueError>{
 let bound=whole.filter(|maximum|*maximum<space);
 match bound.unwrap_or(space).checked_sub(owned){
  Some(remaining)=>Ok(owned+remaining.min(capacity)),
  None=>Err(ValueError::new(ValueRefusalKind::OwnershipLimit,match bound{Some(maximum)=>format!("native turn capacity: {owned} owned bytes already exceed the whole maximum of {maximum} bytes (turn capacity {capacity})"),None=>format!("native turn capacity: {owned} owned bytes exceed the address space of {space} bytes (turn capacity {capacity})")}))
 }
}
''')
fixture=R/"🎟️turn/🧪️tests/🧫️fixtures/🔣️.json"
v=json.loads(fixture.read_text(),object_pairs_hook=collections.OrderedDict)
for row in v["cases"]:
    if row["id"] in("retained-address-space-refused","retained-unsigned-refused"):
        row["id"]=row["id"].replace("refused","bounded")
        row["expected"].update({"outcome":"complete","maximumDuringBytes":"addressSpace","maximumAfterBytes":"addressSpace"})
g=1<<31
v["boundedSpaces"]=[
 {"id":"wasm32-memory-grant-fits-an-empty-owner","spaceBytes":g-1,"ownedBytes":0,"turnCapacityBytes":g,"wholeMaximumBytes":None,"expected":{"maximumBytes":g-1}},
 {"id":"wasm32-memory-grant-over-earlier-ownership","spaceBytes":g-1,"ownedBytes":4096,"turnCapacityBytes":g,"wholeMaximumBytes":None,"expected":{"maximumBytes":g-1}},
 {"id":"wasm32-capacity-plus-ownership-past-the-space","spaceBytes":g-1,"ownedBytes":g-64,"turnCapacityBytes":1<<24,"wholeMaximumBytes":None,"expected":{"maximumBytes":g-1}},
 {"id":"wasm32-whole-above-the-space","spaceBytes":g-1,"ownedBytes":128,"turnCapacityBytes":64,"wholeMaximumBytes":g,"expected":{"maximumBytes":192}},
 {"id":"small-turn-under-a-whole","spaceBytes":g-1,"ownedBytes":4,"turnCapacityBytes":3,"wholeMaximumBytes":32,"expected":{"maximumBytes":7}},
 {"id":"ownership-above-the-whole","spaceBytes":g-1,"ownedBytes":40,"turnCapacityBytes":8,"wholeMaximumBytes":32,"expected":{"refusalNames":["40","whole maximum","32","8"]}},
 {"id":"ownership-above-the-space","spaceBytes":1024,"ownedBytes":2048,"turnCapacityBytes":8,"wholeMaximumBytes":None,"expected":{"refusalNames":["2048","address space","1024","8"]}}
]
fixture.write_text(json.dumps(v,indent=2,ensure_ascii=False)+"\n")
law=R/"🎟️turn/🧪️tests/🧮️address-space/🦀️.rs"; law.parent.mkdir(exist_ok=True)
law.write_text('''//! 🧮️ A turn's capacity is bounded by the address space of its target, whatever the host's own pointer width.
use semio_framework_value_receiving::turn::maximum_in;
#[test]
fn turn_capacity_is_cut_to_the_address_space_and_refusals_carry_their_numbers(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
 let number=|value:&serde_json::Value|usize::try_from(value.as_u64().unwrap()).unwrap();
 for row in fixture["boundedSpaces"].as_array().unwrap(){
  let id=row["id"].as_str().unwrap();
  let actual=maximum_in(number(&row["spaceBytes"]),number(&row["ownedBytes"]),number(&row["turnCapacityBytes"]),row["wholeMaximumBytes"].as_u64().map(|maximum|maximum as usize));
  match row["expected"]["refusalNames"].as_array(){
   Some(names)=>{let refusal=actual.expect_err(id).to_string();for name in names{assert!(refusal.contains(name.as_str().unwrap()),"{id}: {refusal}")}}
   None=>assert_eq!(actual.unwrap(),number(&row["expected"]["maximumBytes"]),"{id}"),
  }
 }
}
''')
cargo=R/"📦️packages/🦀️rust/Cargo.toml"; c=cargo.read_text()
if "address-space" not in c:
    c=c.replace("[dev-dependencies]\n",'[dev-dependencies]\nserde_json = "1.0.140"\n')
    c+='\n[[test]]\nname = "turn-address-space"\npath = "../../🎟️turn/🧪️tests/🧮️address-space/🦀️.rs"\n'
    cargo.write_text(c)
