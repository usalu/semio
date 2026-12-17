import {resolve,join} from "node:path";
const dir=import.meta.dir,out=join(dir,"🗑️generated","viewer-mount-query");await Bun.$`mkdir -p ${out}`.quiet();
const candidate=resolve(dir,"viewer-mount-display-query.rs"),identity=resolve("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🪪️identity/🦀️.rs");
const source=`use std::{cell::RefCell,rc::Rc};
#[path=${JSON.stringify(identity)}]mod identity_source;use identity_source::SceneIdentity;
#[derive(Clone,Copy)]struct AppRenderOperationContext(SceneIdentity);
fn identity(render:AppRenderOperationContext)->SceneIdentity{render.0}
struct Scene{pixel:u8}struct State{identity:SceneIdentity,job_id:u64,visual:Option<Scene>}
#[derive(Clone,Copy)]struct Instance{identity:SceneIdentity,visual:Option<usize>}
struct Registry{instances:[Option<Instance>;2],shells:[Rc<RefCell<Option<State>>>;2]}
const INSTANCES:usize=2;
thread_local!{static MOUNTED:RefCell<Registry>=RefCell::new(Registry{instances:[None,None],shells:std::array::from_fn(|_|Rc::new(RefCell::new(None)))})}
pub struct MountedSceneQuery<'a>{scene:&'a Scene,source:SceneIdentity,build:u64}
include!(${JSON.stringify(candidate)});
fn main(){
 let old=SceneIdentity{instance:1,base:2,generation:1,revision:[1;32]};let next=SceneIdentity{generation:2,revision:[2;32],..old};
 MOUNTED.with(|r|{let mut r=r.borrow_mut();r.instances[1]=Some(Instance{identity:next,visual:Some(0)});*r.shells[0].borrow_mut()=Some(State{identity:old,job_id:19,visual:Some(Scene{pixel:12})});});
 assert!(with_display_query(AppRenderOperationContext(old),|_|()).is_none());
 assert_eq!(with_display_query(AppRenderOperationContext(next),|q|(q.scene.pixel,q.source.generation,q.build)),Some((12,1,19)));
 MOUNTED.with(|r|{let r=r.borrow();let _busy=r.shells[0].borrow_mut();assert!(with_display_query(AppRenderOperationContext(next),|_|()).is_none())});
 MOUNTED.with(|r|{let r=r.borrow();*r.shells[0].borrow_mut()=Some(State{identity:next,job_id:20,visual:Some(Scene{pixel:99})});});
 assert_eq!(with_display_query(AppRenderOperationContext(next),|q|(q.scene.pixel,q.source.generation,q.build)),Some((99,2,20)));
 let foreign=SceneIdentity{instance:3,..next};assert!(with_display_query(AppRenderOperationContext(foreign),|_|()).is_none());
 println!("mounted display identity, old visual, busy borrow and replacement passed");
}
`;
await Bun.write(join(out,"shim.rs"),source);
const rustc=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"),exe=join(out,"test");
for(const cmd of [[rustc,"--edition=2021",join(out,"shim.rs"),"-o",exe],[exe]]){let r=Bun.spawnSync(cmd,{stdout:"inherit",stderr:"inherit"});if(r.exitCode)process.exit(r.exitCode)}
