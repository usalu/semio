import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,rmSync,symlinkSync,unlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {captureCheckoutSnapshotV1,verifyCheckoutSnapshotV1} from "../🟦️.ts";
import fixture from "./bound-dependencies.json" with {type:"json"};
import schema from "./bound-dependencies.schema.json" with {type:"json"};

test("strict verification admits only bound directories at recorded dependency links",async()=>{
 if(process.platform==="win32")return;
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"bound-")),live=join(root,"live");
  try{mkdirSync(live);mkdirSync(join(live,"node_modules"));writeFileSync(join(live,"source"),"source");symlinkSync("source",join(live,"alias"));
   const snapshot=await captureCheckoutSnapshotV1({workspace:live,state:join(root,"state"),environment:{SEMIO_LAND_CACHE:join(root,"base")},entries:["source","alias","node_modules"],readOnly:false});
   if(row.bound){unlinkSync(join(snapshot.root,"node_modules"));mkdirSync(join(snapshot.root,"node_modules"));writeFileSync(join(snapshot.root,"node_modules","installed"),"dependency");}
   if(row.name==="other-link-changed"){unlinkSync(join(snapshot.root,"alias"));symlinkSync("other",join(snapshot.root,"alias"));}
   if(row.name==="source-changed")writeFileSync(join(snapshot.root,"source"),"tampered");
   if(row.name==="unrecorded-directory"){mkdirSync(join(snapshot.root,"other"));mkdirSync(join(snapshot.root,"other","node_modules"));writeFileSync(join(snapshot.root,"other","node_modules","file"),"extra");}
   if(row.name==="dependency-file"){unlinkSync(join(snapshot.root,"node_modules"));writeFileSync(join(snapshot.root,"node_modules"),"wrong");}
   const oracle=db.query<{ok:number},[string]>("select ?1 in ('original','bound') as ok").get(row.name)!;
   expect(Boolean(oracle.ok)).toBe(row.accepted);
   const result=await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true,boundDependencies:true});expect(result.ok&&result.extra.length===0,row.name).toBe(row.accepted);
   await expect(verifyCheckoutSnapshotV1(snapshot.root,{boundDependencies:true})).rejects.toThrow("Bound dependencies require strict link verification");
   if(row.bound)expect((await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true})).ok).toBe(false);
  }finally{rmSync(root,{recursive:true,force:true});}
 }}finally{db.close();}
});
