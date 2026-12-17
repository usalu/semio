import assert from "node:assert/strict";
import {resolve} from "node:path";
const engine="🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/",registry=engine+"🧠️native-registry/";
const registryPath=registry+"🦀️.rs", publication=engine+"📮️native-publication/🦀️.rs", solid=registry+"🏗️solid-transaction/", solidRoot=solid+"🦀️.rs", bodyPath=solid+"🪚️dovetail/🦀️.rs";
const laws=engine+"🧪️tests/", manifest=laws+"📦️packages/🦀️rust/Cargo.toml", lawPath=laws+"🪚️dovetail/🦀️.rs", fixturePath=laws+"🪚️dovetail/🔣️.json";
const read=async p=>globalThis.dovetailKernelPrefix?.get(p)??await Bun.file(p).text();
const [beforeRegistry,beforePub,beforeManifest,beforeSolid]=await Promise.all([registryPath,publication,manifest,solidRoot].map(read));
const once=(text,anchor,replacement)=>{assert.equal(text.split(anchor).length,2,anchor);return text.replace(anchor,()=>replacement);};
const body=await Bun.file(new URL("./dovetail-tapered-capsule.rs",import.meta.url)).text();
const anchor="pub use semio_framework_3d_brep_solid_transaction::{";
const afterRegistry=once(beforeRegistry,anchor,anchor+"build_dovetail_capsule, ");
const afterSolid=beforeSolid.trimEnd()+"\n\n#[path = \"🪚️dovetail/🦀️.rs\"]\nmod dovetail;\npub use dovetail::build_dovetail_capsule;\n";
const method=
'    /// 🛠️ Cuts one closed, flared half-blind socket after checking the original aligned stock.\\n'+
'    pub fn dovetail_socket_sync(&mut self, input: &GeometryHandle, datum: [f64;3], stroke: f64, depth: f64, top_radius: f64, bottom_radius: f64, outside: f64) -> Result<(GeometryHandle,f64),BrepError> {\\n'+
'        let invalid = || BrepError::InvalidInput("dovetail socket requires a live aligned box, the open top edge and an intact web".into());\\n'+
'        let Some(SolidPrimitive::Box { origin, width, depth: stock_depth, height }) = self.native.live_translatable_box(input.as_str()) else { return Err(invalid()) };\\n'+
'        let tol = Tol::DEFAULT.value();\\n'+
'        let taper = (bottom_radius - top_radius) / depth;\\n'+
'        if !datum.into_iter().chain([stroke,depth,top_radius,bottom_radius,outside,taper]).all(f64::is_finite) || stroke <= tol || depth <= tol || height-depth <= tol || top_radius <= tol || bottom_radius-top_radius <= tol || outside-bottom_radius <= tol || width-stroke-bottom_radius <= tol || datum[1]-origin.y-bottom_radius <= tol || origin.y+stock_depth-datum[1]-bottom_radius <= tol || (datum[0]-origin.x).abs() > tol || (datum[2]-origin.z-height).abs() > tol { return Err(invalid()); }\\n'+
'        let extension = top_radius / (2.0 * taper);\\n'+
'        let body = semio_framework_3d_brep_native_registry::build_dovetail_capsule(outside+stroke,bottom_radius,top_radius*0.5,depth+extension).ok_or_else(invalid)?;\\n'+
'        let issues: Vec<_> = validate_body(&body).into_iter().filter(|issue| !issue.code.starts_with("warning-")).collect();\\n'+
'        if !issues.is_empty() { return Err(BrepError::Operation(format!("dovetail cutter failed validation: {issues:?}"))); }\\n'+
'        let tool = self.native.merge_representation(body).into_iter().next().ok_or_else(|| BrepError::Operation("dovetail boundary has no solid".into()))?;\\n'+
'        let start = [origin.x-outside, datum[1], origin.z+height-depth];\\n'+
'        let mut temporary = vec![tool.clone()];\\n'+
'        let result = (|| {\\n'+
'            let blank = self.translate_sync(input, start.map(|value| -value))?;\\n'+
'            temporary.push(blank.clone());\\n'+
'            let original = self.precise_volume_sync(&blank)?;\\n'+
'            let cut = self.compound_cut_sync(&blank,&[tool])?;\\n'+
'            temporary.push(cut.clone());\\n'+
'            self.validate_gate_sync(&cut).map_err(|issues| BrepError::Operation(format!("dovetail remainder failed validation: {issues:?}")))?;\\n'+
'            let remainder = self.precise_volume_sync(&cut)?;\\n'+
'            let expected = depth * (stroke*(top_radius+bottom_radius) + std::f64::consts::PI*(top_radius*top_radius + top_radius*bottom_radius + bottom_radius*bottom_radius)/6.0);\\n'+
'            if !remainder.is_finite() || (original-remainder-expected).abs() > 1e-12_f64.max(expected*1e-5) { return Err(BrepError::Operation(format!("dovetail removed {}; expected {expected}",original-remainder))); }\\n'+
'            let placed = self.translate_sync(&cut,start)?;\\n'+
'            if let Err(issues) = self.validate_gate_sync(&placed) { self.dispose_sync(&placed); return Err(BrepError::Operation(format!("translated dovetail failed validation: {issues:?}"))); }\\n'+
'            Ok((placed,remainder))\\n'+
'        })();\\n'+
'        for handle in temporary.into_iter().rev() { self.dispose_sync(&handle); }\\n'+
'        result\\n'+
'    }\\n\\n';
const publicationAnchor="    pub fn top_entry_bore_sync(";
const afterPub=once(beforePub,publicationAnchor,method.replaceAll("\\n","\n")+publicationAnchor);
const afterManifest=beforeManifest.trimEnd()+'\n\n[[test]]\nname = "dovetail_socket"\npath = "../../🪚️dovetail/🦀️.rs"\n';
Bun.TOML.parse(afterManifest);
const full=JSON.parse(await Bun.file(new URL("./wood-dovetail-router-socket.json",import.meta.url)).text());
const fixture=JSON.stringify({stock:full.stock,datum:full.datum,routeLength:full.routeLength,assumed:full.assumed,expected:full.expected},null,2)+"\n";
const law=
'//! 🪚️ Exact dovetail cutoff law at separate world coordinates.\\n'+
'use semio_framework_3d_brep_engine::Brep;\\n'+
'#[test]\\n'+
'fn open_entry_taper_and_stopped_end_conserve_the_web() {\\n'+
'    let f: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();\\n'+
'    let [min,max]:[[f64;3];2] = serde_json::from_value(f["stock"].clone()).unwrap();\\n'+
'    let datum:[f64;3] = serde_json::from_value(f["datum"].clone()).unwrap();\\n'+
'    let assumed = |key| f["assumed"][key].as_f64().unwrap();\\n'+
'    let stroke = f["routeLength"].as_f64().unwrap();\\n'+
'    let [depth,top,bottom] = ["depth","topRadius","bottomRadius"].map(assumed);\\n'+
'    let outside = bottom+0.003;\\n'+
'    let expected=f["expected"]["removedVolume"].as_f64().unwrap();\\n'+
'    for shift in [[0.0;3],[4.1,-3.3,1.3]] {\\n'+
'        let mut kernel = Brep::new();\\n'+
'        let [w,d,h] = std::array::from_fn(|i| max[i]-min[i]);\\n'+
'        let stock = kernel.box_prim_sync(w,d,h).unwrap();\\n'+
'        let stock = kernel.translate_sync(&stock,shift).unwrap();\\n'+
'        let moved = |p:[f64;3]| std::array::from_fn(|i| p[i]+shift[i]);\\n'+
'        let (part,vol)=kernel.dovetail_socket_sync(&stock,moved(datum),stroke,depth,top,bottom,outside).unwrap();\\n'+
'        kernel.validate_gate_sync(&part).unwrap();\\n'+
'        assert!((w*d*h-vol-expected).abs() < expected*1e-5);\\n'+
'        for (x,y,z,inside) in [(0.001,0.0045,0.016,true),(0.001,0.0045,0.008,false),(0.03+0.001,0.001,0.012,false),(0.03+0.004,0.004,0.012,true),(0.01,0.0,0.004,true),(0.04,0.0,0.012,true)] {\\n'+
'            let class = kernel.classify_point_sync(&part,moved([x,datum[1]+y,z])).unwrap();\\n'+
'            assert_eq!(format!("{class:?}"),if inside { "Inside" } else { "Outside" }, "{x} {y} {z}");\\n'+
'        }\\n'+
'        assert!(kernel.dovetail_socket_sync(&stock,moved([0.001,datum[1],datum[2]]),stroke,depth,top,bottom,outside).is_err());\\n'+
'        assert!(kernel.dovetail_socket_sync(&stock,moved(datum),stroke,depth,top,bottom,bottom).is_err());\\n'+
'        assert!(kernel.dovetail_socket_sync(&stock,moved(datum),stroke,h,top,bottom,outside).is_err());\\n'+
'    }\\n'+
'}\\n';
const lawSource=law.replaceAll("\\n","\n");
for(const path of [bodyPath,lawPath,fixturePath]) {assert(!await Bun.file(path).exists(),path);assert(Buffer.byteLength(resolve(path))<=256,path);}
for(const source of [afterRegistry,afterSolid,afterPub,body,lawSource]) {
    const rustfmt=process.env.SEMIO_DOVETAIL_RUSTFMT??Bun.which("rustfmt");
    assert(rustfmt,"The pinned toolchain must supply rustfmt.");
    const result=Bun.spawnSync([rustfmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(source),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,result.stderr.toString());
}
export const plannedEdits=[[registryPath,beforeRegistry,afterRegistry],[solidRoot,beforeSolid,afterSolid],[bodyPath,null,body],[publication,beforePub,afterPub],[manifest,beforeManifest,afterManifest],[lawPath,null,lawSource],[fixturePath,null,fixture]];
console.log("Seven guarded Dovetail analytic boundary and native law paths staged. Native execution is pending.");
