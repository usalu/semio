import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/";
const paths=[root+"🔀️flow-and-scene-converters/🦀️.rs",root+"🔀️flow-steps/🦀️.rs"];
const before=await Promise.all(paths.map(p=>readFile(p,"utf8")));
const fixture=await Bun.file(import.meta.dir+"/biscuit-joiner-crescent.json").json();
const fields=Object.keys(fixture.settings),snake=k=>k.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
const once=(text,old,next)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next);};
const noTool=" | ProcessMeasure::ForstnerBore { .. }";
assert.equal(before[0].split(noTool).length,3);
const scene=before[0].replaceAll(noTool,noTool+" | ProcessMeasure::BiscuitJoinerSlot { .. }");
const write=before[1].split("\n").find(l=>l.trimStart().startsWith("ProcessMeasure::ForstnerBore {")&&l.includes("=>"));
assert(write);
const bindingList=fields.map(snake).join(", ");
const record=[...fields.map(k=>'("'+k+'",*'+snake(k)+')'),...[0,1,2].map(i=>'("datum'+i+'",datum['+i+'])')];
const encoder='        ProcessMeasure::BiscuitJoinerSlot { '+bindingList+',datum } => {\n'
    +'            for (key,value) in ['+record.join(", ")+'] {params.push(FlowParam{key:key.into(),value:value.to_string()});}\n        }\n';
const read='        "forstnerBore" => {';
const decoder='        "biscuitJoinerSlot" => {\n'
    +'            if node.params.iter().any(|p|p.key.starts_with("pose")) {return Err("Biscuit joiner slot has no pose".into());}\n'
    +'            let radius=required_positive("radius")?;\n            let depth=required_positive("depth")?;\n'
    +'            if depth>=radius{return Err("Biscuit joiner requires a bounded crescent".into());}\n'
    +'            ProcessMeasure::BiscuitJoinerSlot { '+fields.map(k=>["radius","depth"].includes(k)?k:snake(k)+':required_positive("'+k+'")?').join(", ")
    +',datum:['+[0,1,2].map(i=>'required_finite("datum'+i+'")?').join(", ")+'] }\n        }\n';
const steps=once(once(before[1],write,encoder+write),read,decoder+read);
const edits=[[paths[0],before[0],scene],[paths[1],before[1],steps]];
for(const [p,,value] of edits){
    const checked=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(checked.exitCode,0,p+" "+checked.stderr.toString());
}
export const plannedEdits=edits;
console.log("Staged Biscuit Joiner Flow round-trip projection with signed edge datum and no pose.");
