import assert from "node:assert/strict";
import {resolve} from "node:path";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const graphics="🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/";
const placement=root+graphics+"🦀️.rs", preview=root+"📌️panels/👁️preview/🦀️.rs", manifest=root+"📌️panels/📦️packages/🦀️rust/Cargo.toml";
const prefix=globalThis.placementPreviewPrefix??new Map();
const read=path=>prefix.get(path)??Bun.file(path).text();
const plannedEdits=[];
function once(value,anchor,replacement) {
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
let current=await read(placement);
const original=current;
const modules=[...original.matchAll(/^#\[path = "([^"]+)"\]\nmod (\w+);\npub use \2::(\w+);/gm)];
assert(modules.some(([, ,name])=>name==="rotary_chisel_preview"));
const declaration=[];
for(const [block,file,mod,name] of modules) {
    const path=root+graphics+file;
    assert(Buffer.byteLength(resolve(path))<=256,path);
    const source=await read(path);
    if(/\b(?:super|crate)::/.test(source)) continue;
    assert(source.includes("pub fn "+name),file);
    if(source.includes("use semio_framework::DslValue;"))
        plannedEdits.push([path,source,once(source,"use semio_framework::DslValue;","use semio_framework_value::DslValue;")]);
    current=once(current,block,"pub use semio_s_artifact_process_process3d_panels::preview::"+name+";");
    declaration.push('#[path = "../../'+graphics+file+'"]\nmod '+mod+';\npub use '+mod+'::'+name+';');
}
assert(declaration.some(x=>x.includes("rotary_chisel_preview")));
const priorPreview=await read(preview);
plannedEdits.push([placement,original,current],[preview,priorPreview,priorPreview.trimEnd()+"\n\n"+declaration.join("\n\n")+"\n"]);
const cargo=await read(manifest);
const dependencyLine="semio-framework-pack-json = { workspace = true }\n";
if(!cargo.includes("[dependencies]\n"+dependencyLine)){const nextCargo=once(once(cargo,dependencyLine,""),"[dependencies]\n","[dependencies]\n"+dependencyLine);Bun.TOML.parse(nextCargo);plannedEdits.push([manifest,cargo,nextCargo]);}
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt);
for(const [path,,after] of plannedEdits.filter(([path])=>path.endsWith(".rs"))) {
    const rust=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(rust.exitCode,0,path+" "+rust.stderr.toString());
}
export {plannedEdits};
console.log("Preview presentation now owns "+declaration.length+" standalone machine drawing modules.");
