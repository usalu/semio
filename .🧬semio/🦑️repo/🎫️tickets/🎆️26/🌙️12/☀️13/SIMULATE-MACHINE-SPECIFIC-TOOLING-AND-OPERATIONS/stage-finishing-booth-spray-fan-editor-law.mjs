import assert from "node:assert/strict";
import {resolve} from "node:path";
const prefix=globalThis.finishingSprayEditorPrefix??new Map();
const editor="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const app=editor+"🧪️tests/🔬️spray-finish-app/🦀️.rs";
const manifest=editor+"📦️packages/🦀️rust/Cargo.toml";
const coverage=editor+"📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs";
const cleanup=async path=>prefix.get(path)??await Bun.file(path).text();
const manifestBefore=await cleanup(manifest),coverageBefore=await cleanup(coverage);
const code=await Bun.file(import.meta.dir+"/finishing-spray-app-law.rs").text();
assert(!prefix.has(app)&&!await Bun.file(app).exists());
assert(!manifestBefore.includes('name = "process3d_spray_finish_app"'));
const manifestAfter=manifestBefore+'\n[[test]]\nname = "process3d_spray_finish_app"\npath = "../../🧪️tests/🔬️spray-finish-app/🦀️.rs"\n';
Bun.TOML.parse(manifestAfter);
const anchor='                let fitted: Option<(&str, &str, fn())> = match &capability.recipe {';
assert.equal(coverageBefore.split(anchor).length,2);
const coverageAfter=coverageBefore.replace(anchor,'                if matches!(&capability.recipe,MeasureRecipe::FinishingBoothSprayFan {..}) {assert_eq!((*catalog_id,machine.id.as_str(),capability.id.as_str()),("wood","finishingBooth","sprayFinish"));table.push(format!("| {catalog_id} | {} | {} | spray fan | dedicated process3d_spray_finish_app test | |",machine.id,capability.id));continue;}\n'+anchor);
export const plannedEdits=[[app,null,code],[manifest,manifestBefore,manifestAfter],[coverage,coverageBefore,coverageAfter]];
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(!path.endsWith(".rs"))continue;
    const fmt=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{
        stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe",
    });
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Spray Finish mounted App fixture and independent acceptance target staged.");
