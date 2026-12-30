import {Database} from "bun:sqlite";
const refs={"host":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪟️winit-app/🎞️frame-generation-and-os-host/🦀️.rs","presenter":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🖥️frame-presentation/🎞️present-state-and-engine-closers/🦀️.rs","surface":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🖼️chrome-frame-and-main-window/🦀️.rs","apply":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🔁️runtime-apply/🦀️.rs","osHost":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏠️os-host/🦀️.rs","fixture":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/🧵️world-detach-frame-fence/🔣️.json"};
const fixture=await Bun.file(refs.fixture).json();
const db=new Database(":memory:");
const query=db.query("select case when ?1=0 and ?2=0 and (?3=0 or ?4=1) then 1 else 0 end as safe");
for(const row of fixture.frameAdmission) {
  const oracle=query.get(+row.frameBuild,+row.presentation,+row.componentClose,+row.gpuReturnPending);
  if(Boolean(oracle.safe)!==row.safe) throw new Error(JSON.stringify(row));
}
console.log(fixture.frameAdmission.length+" independent SQLite frame admission cases agree");
const files=Object.fromEntries(await Promise.all(Object.entries(refs).map(async ([name,path])=>[name,await Bun.file(path).text()])));
const pump=files.host.split("fn pump_frame_inputs(")[1]?.split("fn build_and_publish_snapshot_on_original_caller")[0];
const guard=/detached_world_retirement_ready\(\s*self\.frame_build\.has_live_session\(\),\s*self\.presenter\.has_pending_presentation\(\),\s*crate::os_host::component_surface_close_pending\(\),\s*self\.presenter\.detached_world_gpu_return_pending\(\),/;
const faults=[];
if(!guard.test(pump??"")||!pump?.includes("advance_retired_world3d_step(")) faults.push("host lacks three-owner retirement fence");
if(files.apply.includes("advance_world3d_retirement_step_in(")) faults.push("runtime apply can retire the source under a prepared frame");
if(!files.presenter.includes("advance_retired_world3d_step")||!files.presenter.includes("retire_original_mesh_source_step")) faults.push("ordinary retirement lacks the original GPU witness");
if(!files.osHost.includes("presenter.close_component_world_step(")) faults.push("the component close does not borrow the presenter GPU");
const retired=files.surface.split("pub fn advance_world3d_retirement_step_in")[1]?.split("pub fn close_component_world_step")[0]??"";
const component=files.surface.split("pub fn close_component_world_step")[1]??"";
for(const [name,flow] of [["detached",retired],["component",component]]) {
 const gpu=flow.indexOf("return_gpu("), cpu=flow.indexOf("step_world3d_dynamic_retirement(");
 if(gpu<0||cpu<0||gpu>=cpu) faults.push(name+" release precedes exact GPU source return");
}
if(faults.length){console.error(faults.join("\n"));process.exitCode=1;}else console.log("The production frame fence, detached close, and exact component close share the GPU-return order");
