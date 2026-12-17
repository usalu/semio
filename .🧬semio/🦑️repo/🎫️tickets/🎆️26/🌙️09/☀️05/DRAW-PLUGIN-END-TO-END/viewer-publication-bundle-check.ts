import {resolve,join} from "node:path";
const dir=import.meta.dir, out=join(dir,"🗑️generated","viewer-bundle");
await Bun.$`mkdir -p ${out}`.quiet();
const identity=resolve("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🪪️identity/🦀️.rs");
const source=resolve(dir,"viewer-publication-bundle-candidate.rs");
const shim=`extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_draw_drawing_scene;
#[derive(Default)] pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize}
#[derive(Default)] pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
#[path=${JSON.stringify(identity)}] pub mod identity;
pub mod preparation{#[derive(Default)] pub struct DocumentScenePlan{_nonzero:u8}}
#[path=${JSON.stringify(source)}] pub mod candidate;`;
await Bun.write(join(out,"shim.rs"),shim);
const rustc=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
const exe=join(out,"bundle-test");
for(const cmd of [[rustc,"--edition=2021","--test",join(out,"shim.rs"),"-o",exe],[exe]]){const r=Bun.spawnSync(cmd,{stdout:"inherit",stderr:"inherit"});if(r.exitCode)process.exit(r.exitCode)}
