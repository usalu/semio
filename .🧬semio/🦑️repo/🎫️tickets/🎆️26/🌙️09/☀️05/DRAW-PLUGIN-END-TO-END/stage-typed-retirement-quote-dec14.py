"""🧷 Correct the canonical retirement fixture to fund its selected structural quote."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
from hashlib import sha256
import json
t=Path(__file__).parent;g=t/"🗑️generated"
source=g/"wgpu-typed-download-final-abort-dec14.zip"
assert sha256(source.read_bytes()).hexdigest()=="18ddbd5da23b39b9a3c9672b33c5fc00e73e5002f515ef95327322cf0acc083c"
with ZipFile(source) as z:data={n:z.read(n) for n in z.namelist()}
m=json.loads(data.pop("stage.json"))
paths=[p for p in m["bases"] if p.endswith("/🧪️tests/📤️segmented-download/🦀️.rs")];assert len(paths)==1
p=paths[0];s=data["tree/"+p].decode()
def replace(a,b):
 global s
 assert s.count(a)==1,(a,s.count(a))
 s=s.replace(a,b)
diag='            eprintln!("DIAG copy {copy} grant {grant:?} step {step:?} terminal {}", owner.terminal_is_empty());\n'
assert s.count(diag)==1;s=s.replace(diag,"")
a="""        let birth = owner.next_capacity_byte_demand(copy).unwrap();
        assert_ne!(birth, 0);
        for grant in [RetainedCloneGrant::default(), RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: birth - 1, maximum_release_bytes: owner.next_release_byte_demand().unwrap(), maximum_depth: owner.next_depth_demand().unwrap() }] {
            let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| semio_framework_value_clone_source_testing::drive::drive(grant, owner.next_computational_work(grant.maximum_copy_bytes).unwrap(), |effect| owner.step(grant.maximum_copy_bytes, effect)).result.unwrap());"""
b="""        let initial = owner.next_demand(copy).unwrap();
        assert!(initial.capacity_bytes > 0 && initial.copy_bytes > 0);
        for grant in [
            RetainedCloneGrant::default(),
            RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: initial.copy_bytes - 1, maximum_capacity_bytes: initial.capacity_bytes, maximum_release_bytes: initial.release_bytes, maximum_depth: initial.depth },
            RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy.max(initial.copy_bytes), maximum_capacity_bytes: initial.capacity_bytes - 1, maximum_release_bytes: initial.release_bytes, maximum_depth: initial.depth },
        ] {
            let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| semio_framework_value_clone_source_testing::drive::drive(grant, owner.next_computational_work(copy).unwrap(), |effect| owner.step(copy, effect)).result.unwrap());"""
replace(a,b)
a="""            let ((capacity, release, depth), heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| (owner.next_capacity_byte_demand(copy).unwrap(), owner.next_release_byte_demand().unwrap(), owner.next_depth_demand().unwrap()));
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: capacity, maximum_release_bytes: release, maximum_depth: depth };
            let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| semio_framework_value_clone_source_testing::drive::drive(grant, owner.next_computational_work(grant.maximum_copy_bytes).unwrap(), |effect| owner.step(grant.maximum_copy_bytes, effect)).result.unwrap());"""
b="""            let (demand, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| owner.next_demand(copy).unwrap());
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| semio_framework_value_clone_source_testing::drive::drive(grant, owner.next_computational_work(copy).unwrap(), |effect| owner.step(copy, effect)).result.unwrap());"""
replace(a,b)
a="""            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: owner.next_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: owner.next_release_byte_demand().unwrap(), maximum_depth: owner.next_depth_demand().unwrap() };"""
b="""            let demand = owner.next_demand(copy).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };"""
replace(a,b)
a="owner.next_computational_work(denied.maximum_copy_bytes).unwrap(), |effect| owner.step(denied.maximum_copy_bytes, effect)"
b="owner.next_computational_work(copy).unwrap(), |effect| owner.step(copy, effect)"
replace(a,b)
a="owner.next_computational_work(grant.maximum_copy_bytes).unwrap(), |effect| owner.step(grant.maximum_copy_bytes, effect)"
b="owner.next_computational_work(copy).unwrap(), |effect| owner.step(copy, effect)"
replace(a,b)
data["tree/"+p]=s.encode();m["outputs"][p]=sha256(data["tree/"+p]).hexdigest()
m["id"]="wgpu-typed-download-retirement-quote-dec14";m["title"]="Quote Original Download Retirement Work";m["parent"]={"name":source.name,"sha256":sha256(source.read_bytes()).hexdigest()}
data["stage.json"]=json.dumps(m,ensure_ascii=False,sort_keys=True).encode()
out=g/"wgpu-typed-download-retirement-quote-dec14.zip"
with ZipFile(out,"w",ZIP_DEFLATED,compresslevel=3) as z:
 for name,value in sorted(data.items()):z.writestr(name,value)
with ZipFile(out) as z:assert z.testzip() is None
print(json.dumps({"archive":out.name,"sha256":sha256(out.read_bytes()).hexdigest(),"bases":len(m["bases"])}))
