import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {verifyColdHandoffSourceV1} from "./bim-cold-handoff.mjs";
import {matchingCompilerReceiptV1} from "./bim-successor-publication.mjs";

test("successor source custody and compiler inputs agree with neutral cases",async()=>{
 const base=new URL("./",import.meta.url),generated=new URL("./🗑️generated/",base);await mkdir(generated,{recursive:true});
 const dir=await mkdtemp(new URL("successor-source-",generated)),workspace=resolve(dir,"workspace"),source=resolve(dir,"source"),sha="a".repeat(64),cut="b".repeat(64),db=new Database(":memory:");
 try {
  await mkdir(workspace,{recursive:true});
  const inputs=[],paths=["runtime/a.rs","runtime/b.rs"],pins=new Map();
  for(const [index,path] of paths.entries()){const full=join(source,path),bytes=`source-${index}`,hash=createHash("sha256").update(bytes).digest("hex");await mkdir(dirname(full),{recursive:true});await writeFile(full,bytes);inputs.push([full,"file",hash]);pins.set(path,hash);}
  const wasm="/out/wasm32-wasip2/prototype/semio_hub_bim_component.wasm";
  const cases=JSON.parse(await readFile(new URL("bim-successor-source.vectors.json",base),"utf8"));
  const schema=JSON.parse(await readFile(new URL("bim-successor-source.schema.json",base),"utf8"));expect(new Ajv().validate(schema,cases)).toBe(true);
  for(const row of cases){
   const native={schema:"semio.cargo.provenance-receipt/v1",cwd:source,status:0,cancelled:false,strings:[],inputs,units:[{message:{reason:"compiler-artifact",target:{name:"semio_hub_bim_component"},filenames:[wasm]},artifacts:[{path:wasm,sha256:row.mode==="wrong-component"?"c".repeat(64):sha}],inputs:row.mode==="missing-input"?[0]:[0,1]}]};
   const hold=async(_workspace,_source,_signal,body)=>body({origin:row.mode==="wrong-origin"?dir:workspace,root:row.mode==="wrong-root"?dir:source,digest:row.mode==="wrong-cut"?"d".repeat(64):cut});
   const controller=new AbortController();if(row.mode==="cancelled")controller.abort();
   if(row.mode==="wrong-source")await writeFile(join(source,paths[1]),"changed");
   let accepted=true;try{await verifyColdHandoffSourceV1({workspace,source,digest:cut,receipt:native,wasmSha:sha,pins},controller.signal,hold);}catch{accepted=false;}
   if(row.mode==="wrong-source")await writeFile(join(source,paths[1]),"source-1");
   expect(accepted,row.mode).toBe(row.accepted);expect(accepted).toBe(Boolean(db.query("select ?1 = 'match'").values(row.mode)[0][0]));
  }
 } finally {db.close();await rm(dir,{recursive:true,force:true});}
});

test("successor publication selects one successful matching producer receipt",async()=>{
 const generated=new URL("./🗑️generated/",import.meta.url);await mkdir(generated,{recursive:true});
 const dir=await mkdtemp(new URL("successor-receipt-",generated)),runs=join(dir,"runs"),log=join(dir,"producer.log"),source=join(dir,"source"),sha="a".repeat(64),wasm="/out/wasm32-wasip2/prototype/semio_hub_bim_component.wasm";
 const receipt={schema:"semio.cargo.provenance-receipt/v1",cwd:source,status:0,strings:[],units:[{message:{reason:"compiler-artifact",target:{name:"semio_hub_bim_component"},filenames:[wasm]},artifacts:[{path:wasm,sha256:sha}]}]};
 try{
  const first=join(runs,"run1","r","provenance"),second=join(runs,"run2","r","provenance");await mkdir(first,{recursive:true});await mkdir(second,{recursive:true});
  await writeFile(log,"components/runs/run1\ncomponents/runs/run2\n");
  await writeFile(join(first,"cargo-unit-provenance-1.json"),JSON.stringify(receipt));
  await writeFile(join(second,"cargo-unit-provenance-2.json"),JSON.stringify({...receipt,cwd:source+"-other"}));
  expect(await matchingCompilerReceiptV1(log,runs,source,sha)).toBe(join(first,"cargo-unit-provenance-1.json"));
  await writeFile(join(second,"cargo-unit-provenance-2.json"),JSON.stringify(receipt));
  await expect(matchingCompilerReceiptV1(log,runs,source,sha)).rejects.toThrow("Expected one matching BIM compiler receipt");
  await expect(matchingCompilerReceiptV1(log,runs,source,"b".repeat(64))).rejects.toThrow("Expected one matching BIM compiler receipt");
 }finally{await rm(dir,{recursive:true,force:true});}
});
