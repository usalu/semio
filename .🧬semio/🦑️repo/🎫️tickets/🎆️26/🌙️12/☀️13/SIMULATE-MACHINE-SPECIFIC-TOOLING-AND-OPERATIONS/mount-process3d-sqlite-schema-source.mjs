import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d", subset="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const name="semio-s-artifact-process-process3d-snapshot-sources";
const edits=[];
async function edit(path,from,to) {
    const before=await readFile(path,"utf8");
    assert.equal(before.split(from).length,2,path);
    edits.push([path,before,before.replace(from,to)]);
}
const library=subset+"/🧬️schema/📸️snapshot/🗣️sources/🦀️.rs";
const sql=subset+"/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql";
const dialectOffset="../../../🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql";
const marker='pub const PROTO: &str = include_str!("../🛰️.proto");';
await edit(library,marker,marker+'\npub const SQLITE: &str = include_str!("'+dialectOffset+'");');
await edit(subset+"/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs",
    'const SQL: &str = include_str!("🗄️.sql");',
    'const SQL: &str = semio_s_artifact_process_process3d_snapshot_sources::SQLITE;');
await edit(subset+"/🧬️schema/📦️packages/🦀️rust/Cargo.toml",
    "[dependencies]\n","[dependencies]\n"+name+" = { workspace = true }\n");
for(const path of [root+"/Cargo.lock","🌎️hub/Cargo.lock"]){
    const l=await readFile(path,"utf8"), start=l.indexOf('name = "semio-s-artifact-process-process3d-model"\n');
    const end=l.indexOf("[[package]]",start);
    assert(start>=0&&end>start,path);
    const section=l.slice(start,end);
    const dep=' "semio-s-artifact-process-process3d-reference-solids",';
    assert(section.includes(dep),path);
    await edit(path,section,section.replace(dep,dep+'\n "'+name+'",'));
}
const closure=edits[0][2], expected=await readFile(sql);
const files=Array.from(closure.matchAll(/include_str!\("([^"]+)"\)/g), entry=>entry[1]);
const values=await Promise.all(files.map(path=>readFile(library+"/../"+path).catch(()=>readFile(library.slice(0,library.lastIndexOf("/")+1)+path))));
assert(values.at(-1).equals(expected));
const bytes=values.reduce((n,value)=>n+value.byteLength,Buffer.byteLength(closure));
assert(bytes<262144);
for(const [path,before,after] of edits) {
    if(path.endsWith(".lock")||path.endsWith(".toml")) Bun.TOML.parse(after);
    if(!Bun.argv.includes("--apply")) continue;
    assert.equal(await readFile(path,"utf8"),before,path);
    await writeFile(path,after);
}
console.log(JSON.stringify({publicationBytes:bytes,modelBytesRemoved:expected.byteLength,applied:Bun.argv.includes("--apply")}));
