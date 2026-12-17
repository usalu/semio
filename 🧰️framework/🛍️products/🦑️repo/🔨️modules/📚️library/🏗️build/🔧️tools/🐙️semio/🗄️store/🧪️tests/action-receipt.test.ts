import {expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {link,mkdir,open,realpath,rm,stat,symlink,utimes,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {createTestScratchDirectoryV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "../../🧪️tests/action-receipt.json" with {type:"json"};
import {SemioStoreV1} from "../🟦️.ts";

test("exact action status observes only the closed no-output receipt",async()=>{
 const root=await realpath(createTestScratchDirectoryV1("semio-action-receipt"));
 const store=new SemioStoreV1(join(root,"actions")),query=fixture.query,path=store.entry(query.key);
 const oracle=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Entry"});
 const emptyDigest=createHash("sha256").update("[]").digest("hex");
 const valid=fixture.cases.find(row=>row.status==="matched")!.value;
 const age=new Date(0);
 try{
  await mkdir(dirname(path),{recursive:true});
  for(const {name,value,status} of fixture.cases){
   await rm(path,{force:true});
   const wire=typeof value==="string"?value:JSON.stringify(value);
   let candidate;
   try{candidate=JSON.parse(wire);}catch{candidate=null;}
   const expected=candidate!==null&&oracle(candidate)
    && candidate.key===query.key&&candidate.task===query.task&&candidate.files.length===0&&candidate.digest===emptyDigest?"matched":"missing";
   expect(expected,name).toBe(status);
   if(value!==null)await writeFile(path,wire);
   expect(await store.actionReceipt(query),name).toEqual({version:1,tool:"semio",...query,status});
  }

  await writeFile(path,JSON.stringify(valid));
  await utimes(path,age,age);
  const original=await stat(path,{bigint:true});
  expect((await store.actionReceipt(query)).status).toBe("matched");
  const after=await stat(path,{bigint:true});
  expect(after.ctimeNs).toBe(original.ctimeNs);
  expect(after.mtimeNs).toBe(original.mtimeNs);

  const oversized=await open(path,"w");
  try{await oversized.truncate(schema.definitions.ActionReceiptPolicy.const.maximumBytes+1);}finally{await oversized.close();}
  expect((await store.actionReceipt(query)).status).toBe("missing");
  await rm(path,{force:true});
  await mkdir(path);
  expect((await store.actionReceipt(query)).status).toBe("missing");
  await rm(path,{recursive:true});
  const elsewhere=join(root,"outside.json");
  await writeFile(elsewhere,JSON.stringify(valid));
  try{
   await symlink(elsewhere,path);
   expect((await store.actionReceipt(query)).status).toBe("missing");
  }catch(error){if(process.platform!=="win32"||(error as NodeJS.ErrnoException).code!=="EPERM")throw error;}

  await rm(path,{force:true});
  await link(elsewhere,path);
  expect((await store.actionReceipt(query)).status).toBe("missing");

  await expect(store.actionReceipt({...query,key:"../outside"})).rejects.toThrow();
  await expect(store.actionReceipt({...query,task:"sample\nother"})).rejects.toThrow();
  await expect(store.actionReceipt(query,AbortSignal.abort())).rejects.toThrow();
 }finally{await rm(root,{recursive:true,force:true});}
});
