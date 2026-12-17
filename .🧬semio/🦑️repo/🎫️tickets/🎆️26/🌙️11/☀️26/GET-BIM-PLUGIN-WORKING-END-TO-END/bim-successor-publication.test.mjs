import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {verifySuccessorSourceV1,SUCCESSOR_INPUTS_V1} from "./bim-successor-publication.mjs";

test("successor source custody and compiler inputs agree with neutral cases",async()=>{
 const base=new URL("./",import.meta.url),generated=new URL("./🗑️generated/",base);await mkdir(generated,{recursive:true});
 const dir=await mkdtemp(new URL("successor-source-",generated)),workspace=resolve(dir,"workspace"),source=resolve(dir,"source"),sha="a".repeat(64),cut="b".repeat(64),db=new Database(":memory:");
 try {
  await mkdir(workspace,{recursive:true});
  const inputs=[];
  for(const [index,path] of SUCCESSOR_INPUTS_V1.entries()){const full=join(source,path),bytes=`source-${index}`;await mkdir(dirname(full),{recursive:true});await writeFile(full,bytes);inputs.push([full,"file",createHash("sha256").update(bytes).digest("hex")]);}
  const wasm="/out/wasm32-wasip2/prototype/semio_hub_bim_component.wasm";
  const cases=JSON.parse(await readFile(new URL("bim-successor-source.vectors.json",base),"utf8"));
  const schema=JSON.parse(await readFile(new URL("bim-successor-source.schema.json",base),"utf8"));expect(new Ajv().validate(schema,cases)).toBe(true);
  for(const row of cases){
   const native={schema:"semio.cargo.provenance-receipt/v1",cwd:source,status:0,cancelled:false,strings:[],inputs,units:[{message:{reason:"compiler-artifact",target:{name:"semio_hub_bim_component"},filenames:[wasm]},artifacts:[{path:wasm,sha256:row.mode==="wrong-component"?"c".repeat(64):sha}],inputs:row.mode==="missing-input"?[0]:[0,1]}]};
   const hold=async(_workspace,_source,_signal,body)=>body({origin:row.mode==="wrong-origin"?dir:workspace,root:row.mode==="wrong-root"?dir:source,digest:row.mode==="wrong-cut"?"d".repeat(64):cut});
   const controller=new AbortController();if(row.mode==="cancelled")controller.abort();
   if(row.mode==="wrong-source")await writeFile(join(source,SUCCESSOR_INPUTS_V1[1]),"changed");
   let accepted=true;try{const result=await verifySuccessorSourceV1(workspace,source,cut,native,sha,controller.signal,hold);expect(result.size).toBe(2);}catch{accepted=false;}
   if(row.mode==="wrong-source")await writeFile(join(source,SUCCESSOR_INPUTS_V1[1]),"source-1");
   expect(accepted,row.mode).toBe(row.accepted);expect(accepted).toBe(Boolean(db.query("select ?1 = 'match'").values(row.mode)[0][0]));
  }
 } finally {db.close();await rm(dir,{recursive:true,force:true});}
});
