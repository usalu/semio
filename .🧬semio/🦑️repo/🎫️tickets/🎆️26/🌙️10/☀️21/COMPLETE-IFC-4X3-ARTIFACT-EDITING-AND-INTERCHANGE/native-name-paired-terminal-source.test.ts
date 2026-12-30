import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🩹️patches/";
const read=(p:string)=>readFileSync(root+p,"utf8");
test("candidate uses actual mounted terminal and controlled original donor close",()=>{
 const actual=read("🎰️surface-slots-and-reconcile-grant/🦀️.rs");
 expect(actual).toContain("authority.close_step_on_original(cx)");
 expect(actual).toContain("grant.maximum_release_bytes<capacity");
 const present=readFileSync("🧰️framework/🔨️modules/🖱️ui/🧠️runtime/🎭️present/🦀️.rs","utf8");
 expect(present).toContain("ComponentTreeProducerFault::Cancelled");
 expect(present).toContain("ComponentTreeProducerFault::DuplicateSiblingKey");
 const donor=readFileSync(import.meta.dir+"/native-name-paired-terminal.fragment.rs","utf8");
 for(const term of ["next_owner_demands::<Vec<u8>>","close_original_effect_step","begin_granted","step_granted","tree.close_step(cx, false)","value.capacity() > 1020","cx.consume_retained","grant.maximum_copy_bytes < std::mem::size_of::<Self>()"])expect(donor).toContain(term);
 const owner=readFileSync(import.meta.dir+"/native-name-paired-terminal.test.rs","utf8");
 for(const term of ["grant.commit_source(&mut source, cx)","step_on_original(generation, cancelled, cx)","caller.retirement_turn", "heap.requested_bytes", "heap.released_bytes", "oversized_opaque_donor_refusal_preserves_original_allocation"])expect(owner).toContain(term);
});
