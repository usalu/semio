import { readFile, mkdir, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const ticket = dirname(fileURLToPath(import.meta.url));
const source = resolve(ticket, "🗑️generated/ifc-epoch-harness");
const output = resolve(ticket, "🗑️generated/ifc-epoch-browser-page");
const pins = {"edition-session.js":"c966e2f8b63259bbfe8392edc3d08467dbd738a1e8093fc3d3062c6757540599", "edition-worker.js":"f6a308db5e4ffe7e9c49b0e1c4bafef1e579476abb01a820209ab3af1ada808b"};
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const files = {};
for (const [name, pin] of Object.entries(pins)) {
  files[name] = await readFile(resolve(source, name));
  assert.equal(sha(files[name]), pin, `Harness pin mismatch: ${name}`);
}
const vectorPath = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-source-cases.json";
const vectors = JSON.parse(await readFile(vectorPath, "utf8"));
assert.deepEqual(vectors.cases.map(row => row.edition), ["IFC4", "IFC2X3"]);
const cases = [];
for (const row of vectors.cases) {
  const raw = await readFile(row.fixture);
  const text = raw.toString("utf8");
  const lines = text.split(/\r?\n/).filter(line => line.startsWith(`#${row.id}=`));
  assert.equal(lines.length, 1);
  assert.equal(lines[0].split(`'${row.originalName}'`).length, 2);
  assert.equal(text.split(`'${row.originalTitle}'`).length, 2);
  cases.push({...row, raw: text, sourceSha256: sha(raw)});
}
await mkdir(output, {recursive:true});
for (const [name, data] of Object.entries(files)) await writeFile(resolve(output, name), data);
await writeFile(resolve(output, "vectors.json"), JSON.stringify({title:vectors.title,newName:vectors.newName,cases}));
await writeFile(resolve(output, "index.html"), `<!doctype html><html lang="en"><meta charset="utf-8"><title>IFC edition worker acceptance</title><body><main><h1>IFC edition worker acceptance</h1><p>Runs the pinned worker against the authored edition fixtures.</p><button id="run" type="button">Run acceptance</button><pre id="status" role="status" aria-live="polite">Ready</pre></main><script type="module" src="./acceptance.js"></script></body></html>`);
await writeFile(resolve(output, "acceptance.js"), String.raw`
import {EditionSession} from "./edition-session.js";
const button=document.getElementById("run"),status=document.getElementById("status");
let count=0,cases=0;
function check(ok,label){if(!ok)throw new Error(label);count++;}
function equal(actual,expected,label){const bytes=new TextEncoder().encode(expected);check(actual.length===bytes.length&&actual.every((v,i)=>v===bytes[i]),label);}
async function read(session){return new Uint8Array(await (await session.save({})).arrayBuffer());}
button.addEventListener("click",async()=>{
 button.disabled=true;count=0;cases=0;status.textContent="Running…";
 try{
  const vectors=await (await fetch("./vectors.json")).json();
  for(const row of vectors.cases){
   status.textContent="Running "+row.edition+"…";
   const pattern=new RegExp("^#"+row.id+"=.+$","m");
   const original="\uFEFF"+row.raw.replace(/\r?\n/g,"\r\n").replace(pattern,line=>line.replace("\u0027"+row.originalName+"\u0027","/* keep this comment */ \u0027"+row.originalName+"\u0027"));
   const replaceName=(text,value)=>text.replace(pattern,line=>line.replace("\u0027"+row.originalName+"\u0027",value));
   const nameOnly=replaceName(original,"\u0027Renamed \u0027\u0027east\u0027\u0027\u0027"),both=nameOnly.replace("\u0027"+row.originalTitle+"\u0027","\u0027"+vectors.title+"\u0027"),unset=replaceName(original,"$").replace("\u0027"+row.originalTitle+"\u0027","\u0027"+vectors.title+"\u0027");
   const session=new EditionSession(row.edition,new Blob([original],{type:"application/x-ifc"}));
   try{
    await session.open({});await session.edit({kind:"set",id:BigInt(row.id),value:row.originalName},{});equal(await read(session),original,row.edition+" same value");await session.edit({kind:"undo"},{});
    await session.edit({kind:"set",id:BigInt(row.id),value:vectors.newName},{});await session.edit({kind:"setFileName",value:vectors.title},{});equal(await read(session),both,row.edition+" edited");
    await session.edit({kind:"undo"},{});equal(await read(session),nameOnly,row.edition+" undo title");await session.edit({kind:"undo"},{});equal(await read(session),original,row.edition+" undo name");
    await session.edit({kind:"redo"},{});await session.edit({kind:"redo"},{});equal(await read(session),both,row.edition+" redo");
    const spatial=new AbortController();let sawSpatial=false;const stoppedSpatial=await session.readSpatial({signal:spatial.signal,progress:event=>{if(event.phase==="spatial-entities"){sawSpatial=true;spatial.abort();}}}).then(()=>false,()=>true);
    check(sawSpatial,row.edition+" spatial progress");check(stoppedSpatial,row.edition+" spatial cancelled");equal(await read(session),both,row.edition+" spatial recovery");
    const exporting=new AbortController();let sawExport=false;const stoppedExport=await session.save({signal:exporting.signal,progress:event=>{if(event.phase==="edition-source-plan"){sawExport=true;exporting.abort();}}}).then(()=>false,()=>true);
    check(sawExport,row.edition+" export progress");check(stoppedExport,row.edition+" export cancelled");equal(await read(session),both,row.edition+" export recovery");
    await session.edit({kind:"set",id:BigInt(row.id),value:null},{});equal(await read(session),unset,row.edition+" unset");await session.edit({kind:"undo"},{});equal(await read(session),both,row.edition+" unset undo");cases++;
   }finally{session.close();}
  }
  const row=vectors.cases.find(row=>row.edition==="IFC2X3"),plain=new TextEncoder().encode(row.raw.replace("HEADER;","HEADER; /* invalid-byte */")),marker=new TextEncoder().encode("invalid-byte"),offset=plain.findIndex((_,i)=>marker.every((v,j)=>plain[i+j]===v));
  check(offset>=0,"UTF-8 invalid marker");const at=offset+3,input=new Uint8Array(plain.length+1);input.set(plain.subarray(0,at));input[at]=255;input.set(plain.subarray(at),at+1);
  const malformed=new EditionSession("IFC2X3",new Blob([input]));try{const failure=await malformed.open({}).then(()=>undefined,error=>error);check(failure?.name==="IfcUtf8Error","invalid UTF-8 refusal");cases++;}finally{malformed.close();}
  status.dataset.result="passed";status.textContent="PASS: "+cases+" cases, "+count+" assertions";
 }catch(error){status.dataset.result="failed";status.textContent="FAIL after "+cases+" cases and "+count+" assertions: "+(error?.stack??error);}
 finally{button.disabled=false;}
});
`);
const emitted = ["index.html","acceptance.js","vectors.json",...Object.keys(pins)];
const manifest = {version:1,files:[]};
for (const name of emitted) {const data=await readFile(resolve(output,name));manifest.files.push({path:name,bytes:data.length,sha256:sha(data)});}
await writeFile(resolve(output,"manifest.json"),JSON.stringify(manifest,null,2)+"\n");
console.log(JSON.stringify({output,manifestSha256:sha(await readFile(resolve(output,"manifest.json"))),files:manifest.files,fixtures:cases.map(({edition,fixture,sourceSha256})=>({edition,fixture,sourceSha256}))},null,2));
