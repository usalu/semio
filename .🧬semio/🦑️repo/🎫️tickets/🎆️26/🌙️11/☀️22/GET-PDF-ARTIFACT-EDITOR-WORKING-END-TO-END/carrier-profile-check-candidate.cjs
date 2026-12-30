const path=require("node:path");
const owner="semio-s-artifact-stdio-pdf-snapshot-carrier", crate="semio_s_artifact_stdio_pdf_snapshot_carrier";
const manifest="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🧬️carrier/📦️packages/🦀️rust/Cargo.toml";
const normal=x=>typeof x==="string"?path.normalize(x).replaceAll("\\","/"):null;
function verifyUnit(capture,receipt,spec) {
 const units=capture.graph?.units?.filter(u=>u.packageName===spec.owner&&u.platform==="wasm32-wasip2"&&u.kind==="library"&&u.operation==="build");
 const unit=units?.length===1?units[0]:null,p=unit?.compilerProfile;
 if(!p||p.name!=="dev"||p.opt_level!=="s"||p.codegen_units!==16||p.lto!=="thin"||p.debug_assertions!==true||p.overflow_checks!==true)throw Error("Carrier unit graph profile mismatch");
 if(!capture.sourceRoot||normal(unit.manifest)!==normal(path.join(capture.sourceRoot,spec.manifest))||unit.name!==spec.crate||typeof unit.packageId!=="string"||!unit.packageId.endsWith("#"+spec.owner+"@0.1.0")||normal(unit.entry)!==normal(path.join(path.dirname(unit.manifest),"🦀️.rs")))throw Error("Carrier graph identity mismatch");
 const byId=new Map(capture.graph.units.map(u=>[u.id,u])),pending=[...(capture.graph.roots??[])],seen=new Set();while(pending.length){const id=pending.pop();if(seen.has(id))continue;seen.add(id);for(const d of byId.get(id)?.dependencies??[])pending.push(d.unit);}
 if(!seen.has(unit.id))throw Error("Carrier graph is not reachable");
 const rows=receipt.units?.filter(({message:m})=>m?.reason==="compiler-artifact"&&m.package_id===unit.packageId&&normal(m.manifest_path)===normal(unit.manifest)&&normal(m.target?.src_path)===normal(unit.entry)&&m.target?.name===unit.name&&m.target.kind?.includes("lib")&&m.filenames?.some(f=>typeof f==="string"&&f.replaceAll("\\","/").includes("/wasm32-wasip2/")));
 const row=rows?.length===1?rows[0]:null,r=row?.message.profile;
 if(!r||r.opt_level!=="s"||r.debug_assertions!==true||r.overflow_checks!==true)throw Error("Carrier receipt mismatch");
 const files=new Set(row.message.filenames.map(normal));
 const found=row.artifacts?.some(a=>{const target=typeof a.path==="number"?receipt.strings?.[a.path]:a.path;return typeof target==="string"&&files.has(normal(target))&&target.replaceAll("\\","/").includes("/wasm32-wasip2/")&&path.isAbsolute(target)&&new RegExp("^lib"+spec.crate+"(?:-[a-f0-9]+)?\\.rlib$").test(path.basename(target))&&/^[a-f0-9]{64}$/.test(a.sha256??"")});
 if(!found)throw Error("Carrier local artifact mismatch");
}
function verifyCarrier(capture,receipt){return verifyUnit(capture,receipt,{owner,crate,manifest});}
module.exports={verifyCarrier,verifyUnit};
