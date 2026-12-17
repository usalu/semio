/** 🧪️ Typechecks the actual viewer projection and scene asset owner against exact cached Wasm dependency metadata. */
import { dirname, join, resolve } from "node:path";
const run=resolve(".cache/b/r/m/components/runs/whshlxi");
const generated=join(import.meta.dir,"🗑️generated","performance-dec10");
const rows=(await Bun.file(join(run,"l","cargo-prototype-00-lean.jsonl")).text()).split("\n").flatMap(line=>{try{return [JSON.parse(line)];}catch{return [];}}).filter(row=>row.reason==="compiler-artifact");
const {units}=await Bun.file(join(run,"l","unit-graph-prototype-00-lean.json")).json();
const unit=(name:string)=>units.find((row:any)=>row.target.name===name&&row.platform==="wasm32-wasip2");
const file=(row:any)=>{
 const mark=row.platform===null?"/prototype/build/":"/"+row.platform+"/prototype/build/";
 const candidates=rows.filter(x=>x.package_id===row.pkg_id&&x.target.name===row.target.name&&JSON.stringify(x.features)===JSON.stringify(row.features))
  .flatMap(row=>row.filenames).filter(path=>path.includes(mark)&&((path.endsWith(".rmeta")&&!row.target.kind.includes("proc-macro"))||path.endsWith(".dylib")));
 return candidates.at(-1);
};
const paths=new Set<string>();
for(const row of rows)for(const path of row.filenames)if(path.endsWith(".rmeta")||path.endsWith(".dylib"))paths.add(dirname(path));
const pixels="semio_framework_pixels",value="semio_framework_value",scene="semio_s_artifact_draw_drawing_scene",json="semio_framework_pack_json";
const dep=(name:string)=>{const u=unit(name);if(!u)throw Error(name);const path=file(u);if(!path)throw Error("No retained Wasm dependency for "+name);return name+"="+path;};
const base="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any";
const asset=resolve(base,"🧬️schema/🎬️scene/🖼️asset/🦀️.rs");
const projection=resolve(base,"👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/📤️json/🦀️.rs");
const compiler=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
function compile(name:string,source:string,externs:string[],output:string){
 const args=["--edition=2021","--target=wasm32-wasip2","-Awarnings","--crate-type=lib","--crate-name",name,"--emit=metadata",source,"-o",output,...[generated,...paths].map(path=>"-Ldependency="+path),...externs.flatMap(extern=>["--extern",extern])];
 const result=Bun.spawnSync([compiler,...args],{stdout:"inherit",stderr:"inherit"});
 if(result.exitCode!==0)process.exit(result.exitCode);
}
const shim=join(generated,"scene-namespace.rs"),shimMetadata=join(generated,"libscene_compat.rmeta");
await Bun.write(shim,"pub use "+scene+"::{raster,identity};\n#[path="+JSON.stringify(asset)+"] pub mod asset;\n");
compile("scene_compat",shim,[dep(scene),dep(pixels),dep(value)],shimMetadata);
const check=join(generated,"viewer-projection.rs");
await Bun.write(check,"#[path="+JSON.stringify(projection)+"] pub mod projection;\n");
compile("viewer_projection",check,[scene+"="+shimMetadata,dep(value),dep(json)],join(generated,"libviewer_projection.rmeta"));
console.log("Wasm metadata check passed with the real scene asset, viewer projection and cached first-party crate APIs.");

if (Bun.argv.includes("--svg")) {
 const svg="semio_s_artifact_stdio_svg",xml="semio_s_artifact_stdio_xml";
 const svgRoot=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base");
 const text=join(svgRoot,"🚪️io/📝️text/📸️snapshot");
 const attrs=await Bun.file(join(text,"🧮️attributes/🦀️.rs")).text();
 const numberStart=attrs.indexOf("struct NumCursor"),numberEnd=attrs.indexOf("// 🚫️async",numberStart);
 const cursorStart=attrs.indexOf("pub fn parse_path_data"),cursorEnd=attrs.indexOf("/// 🧩",cursorStart);
 if(numberStart<0||numberEnd<=numberStart||cursorStart<0||cursorEnd<=cursorStart)throw Error("SVG path parser locator changed");
 const pathSource=join(generated,"svg-path-check.rs");
 await Bun.write(pathSource,attrs.slice(numberStart,numberEnd)+"\n"+attrs.slice(cursorStart,cursorEnd));
 const owner=join(generated,"svg-owner-check.rs");
 const module=join(text,"🧵️xml-input/🦀️.rs");
 const source=[
  "pub mod schema { pub mod snapshot { pub use "+svg+"::schema::snapshot::*; } }",
  "mod svg {",
  " pub mod attributes {",
  "  use crate::schema::snapshot::PathCommand;",
  "  pub use "+svg+"::standards::v1_1::subsets::base::io::text::snapshot::attributes::bind_svg_attribute;",
  "  include!("+JSON.stringify(pathSource)+");",
  " }",
  " pub fn bind_svg_xml_document(xml: "+xml+"::schema::snapshot::XmlDocument) -> Result<crate::schema::snapshot::SvgDocument, String> {",
  "  "+svg+"::standards::v1_1::subsets::base::io::text::snapshot::attributes::bind_svg_document(xml) }",
  " #[path="+JSON.stringify(module)+"] pub mod input;",
  "}",
 ].join("\n");
 await Bun.write(owner,source);
 compile("svg_owner_check",owner,[dep(svg),dep(xml)],join(generated,"libsvg_owner_check.rmeta"));
 console.log("Wasm metadata check passed for actual SVG input, tree binding and path command cursor.");
}

