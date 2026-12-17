import {resolve,join} from "node:path";
const dir=import.meta.dir,out=join(dir,"🗑️generated","viewer-paged-lane");await Bun.$`mkdir -p ${out}`.quiet();
const resource=resolve("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🦀️.rs"),identity=resolve("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🪪️identity/🦀️.rs"),candidate=resolve(dir,"viewer-paged-lane-candidate.rs");
const shim=`extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_draw_drawing_scene;
#[derive(Clone,Copy,Default)]pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize}
#[derive(Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
#[path=${JSON.stringify(identity)}]pub mod identity;
#[path=${JSON.stringify(resource)}]pub mod window_resource;
#[path=${JSON.stringify(candidate)}]pub mod lane;
fn grant(bytes:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1}}
fn main(){
 let stamp=lane::Stamp{source:identity::SceneIdentity{instance:1,base:2,generation:3,revision:[4;32]},build:7};
 let stale=lane::Stamp{build:8,..stamp};
 let text="a".repeat(window_resource::WINDOW_RESOURCE_MAX_BYTES-1)+"🔑tail";
 let(mut owner,_)=match lane::LanePages::admit(text,"window".into(),"surface".into(),"layers".into(),stamp,Vec::with_capacity(2),grant(usize::MAX)){Ok(x)=>x,Err(_)=>panic!("admit")};
 assert!(owner.step(stale,100,grant(usize::MAX)).is_err());
 assert_eq!(owner.step(stamp,1024,grant(0)).ok().unwrap().copied_items,0);
 let mut owner=match owner.finish(stamp,grant(usize::MAX)){Err(x)=>x,Ok(_)=>panic!("partial output")};
 for _ in 0..5000 {owner.step(stamp,1024,grant(usize::MAX)).ok().unwrap();match owner.finish(stamp,grant(usize::MAX)){Err(x)=>owner=x,Ok((done,_))=>{
 assert_eq!(done.segments.len(),2);assert_eq!(done.segments[0].end,window_resource::WINDOW_RESOURCE_MAX_BYTES-1);
 for(i,seg) in done.segments.iter().enumerate(){let body=&done.lane[seg.start..seg.end];let expected=window_resource::WindowResource::new("window",&format!("surface/layers/{i}"),body).unwrap();assert_eq!(seg.resource,expected);let mut witness=window_resource::WindowResourceWitness::new(expected);for index in 1..=expected.pages(){let page=window_resource::WindowResourcePage{resource:expected,index};witness.accept(page,page.text(body).unwrap()).unwrap()}assert_eq!(witness.next(),None)}
 let expected=done.lane.bytes().fold(0xcbf2_9ce4_8422_2325u64,|h,b|(h^u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3));assert_eq!(done.digest,expected);
 println!("actual WindowResource segments, UTF-8 boundaries, witnesses, stale and unpaid checks passed");return;
 }}}
 panic!("did not finish")
}
`;
await Bun.write(join(out,"shim.rs"),shim);
const rustc=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"),exe=join(out,"test");
for(const cmd of [[rustc,"--edition=2021",join(out,"shim.rs"),"-o",exe],[exe]]){let r=Bun.spawnSync(cmd,{stdout:"inherit",stderr:"inherit"});if(r.exitCode)process.exit(r.exitCode)}
