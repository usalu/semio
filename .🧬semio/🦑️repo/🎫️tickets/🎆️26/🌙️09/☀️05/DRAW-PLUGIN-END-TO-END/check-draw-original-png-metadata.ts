/** 🧪️ Typechecks staged sample custody and raw PNG work against retained Wasm metadata. */
import {applyPatch,parsePatch} from "diff";
import {dirname,join,resolve} from "node:path";
import {existsSync} from "node:fs";
const run=resolve(".cache/b/r/m/components/runs",process.argv[2]??"wD3uhZ2"),out=join(import.meta.dir,"🗑️generated","performance-dec10");
const rows=(await Bun.file(join(run,"l","cargo-prototype-00-lean.jsonl")).text()).split("\n").flatMap(line=>{try{return [JSON.parse(line)];}catch{return [];}}).filter(row=>row.reason==="compiler-artifact");
const {units}=await Bun.file(join(run,"l","unit-graph-prototype-00-lean.json")).json();
const paths=new Set<string>();for(const row of rows)for(const path of row.filenames)if(path.endsWith(".rmeta")||path.endsWith(".dylib"))paths.add(dirname(path));
const dep=(name:string,alias=name)=>{const unit=units.find((u:{target:{name:string};platform:string})=>u.target.name===name&&u.platform==="wasm32-wasip2");if(!unit)throw Error(`missing unit ${name}`);const artifact=rows.filter(row=>row.package_id===unit.pkg_id&&row.target.name===name&&JSON.stringify(row.features)===JSON.stringify(unit.features)).flatMap(row=>row.filenames).filter((path:string)=>path.includes("/wasm32-wasip2/prototype/build/")&&path.endsWith(".rmeta")&&existsSync(path)).at(-1);if(!artifact)throw Error(`missing live metadata ${name}`);return `${alias}=${artifact}`;};
const compiler=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
function compile(name:string,source:string,externs:string[],output:string){const args=["--edition=2024","--target=wasm32-wasip2","-Awarnings","--crate-type=lib","--crate-name",name,"--emit=metadata",source,"-o",output,...[out,...paths].map(path=>"-Ldependency="+path),...externs.flatMap(value=>["--extern",value])];const result=Bun.spawnSync([compiler,...args],{stdout:"inherit",stderr:"inherit"});if(result.exitCode!==0)process.exit(result.exitCode);}
const patch=await Bun.file(new URL("raster-samples-candidate.patch",import.meta.url)).text();
const row=parsePatch(patch).find(row=>row.newFileName?.endsWith("🖼️image/🦀️.rs"));if(!row)throw Error("missing staged image owner");
const original=resolve(row.newFileName!.replace(/^b\//,"")),source=applyPatch(await Bun.file(original).text(),row);if(source===false)throw Error("image owner changed");
const image=join(out,"raster-samples-image.rs"),shim=join(out,"raster-samples-lib.rs"),shimMetadata=join(out,"libraster_samples_compat.rmeta");
await Bun.write(image,source);await Bun.write(shim,`#[path=${JSON.stringify(image)}] pub mod image;\n`);
const value="semio_framework_value",pixels="semio_framework_pixels",model="semio_s_artifact_draw_drawing_model";
compile("raster_samples_compat",shim,[dep(value),dep(pixels),dep(model),dep("semio_framework_value_persistent"),dep("semio_s_artifact_draw_drawing_scene"),dep("semio_framework_io_base64","base64_codec")],shimMetadata);
const candidate=resolve(import.meta.dir,"draw-original-png-candidate.rs");
compile("draw_original_png_check",candidate,[dep(value),dep(pixels),dep(model),dep("semio_plugin"),`semio_s_artifact_draw_drawing_io=${shimMetadata}`],join(out,"libdraw_original_png_check.rmeta"));
console.log("staged raw PNG and sample owner passed cached Wasm metadata typecheck");
const jpeg=resolve(import.meta.dir,"draw-original-jpeg-candidate.rs");
compile("draw_original_jpeg_check",jpeg,[dep(value),dep(pixels),dep(model),dep("semio_plugin"),"semio_s_artifact_draw_drawing_io="+shimMetadata],join(out,"libdraw_original_jpeg_check.rmeta"));
console.log("staged raw JPEG owner passed cached Wasm metadata typecheck");
