import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./path-boundary.json" with {type:"json"};
import contract from "./path-boundary.schema.json" with {type:"json"};
import {semioInsideV1,semioOutputAuthorityV1,SemioStoreV1} from "../🟦️.ts";

test("output path boundaries agree with SQLite and survive capture and restore",async()=>{
 expect(new Ajv().validate(contract,fixture)).toBe(true);
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-path-")),work=join(root,"work"),store=new SemioStoreV1(join(root,"store")),db=new Database(":memory:");
 try{
  mkdirSync(work);
  const oracle=db.query("SELECT ?1 <> char(46) AND ?1 <> char(46,46) AND substr(?1,1,3) <> char(46,46,47) AS inside");
  for(const row of fixture.cases){
   expect(Boolean((oracle.get(row.path) as {inside:number}).inside),row.path).toBe(row.inside);
   if(row.inside)expect(()=>semioInsideV1(work,row.path),row.path).not.toThrow();
   else expect(()=>semioInsideV1(work,row.path),row.path).toThrow();
  }
  mkdirSync(join(work,"..edition"));writeFileSync(join(work,"..edition","out.txt"),"retained");
  const captured=await store.capture(work,"p:build","a".repeat(64),["..edition"],true),accept=semioOutputAuthorityV1(work,"p:build",["..edition"],new AbortController().signal);
  expect(captured.missing).toEqual([]);expect(await accept(captured.entry)).toBe(true);
  await store.publish(captured.entry);expect(await store.lookup(captured.entry.key,accept)).toBeDefined();
  rmSync(join(work,"..edition"),{recursive:true});await store.restore(work,captured.entry);
  expect(readFileSync(join(work,"..edition","out.txt"),"utf8")).toBe("retained");
  expect(()=>semioOutputAuthorityV1(work,"p:build",["../escape"],new AbortController().signal)).toThrow();
  expect(await accept({...captured.entry,files:[{path:"../escape",kind:"directory",mode:493}]})).toBe(false);
  const unrelated={...captured.entry,task:"p:other"};
  expect(await accept(unrelated)).toBe(false);
  await store.publish(unrelated);
  expect(await store.lookup(unrelated.key,accept)).toBeUndefined();
  expect(await store.withFlight(unrelated.key,new AbortController().signal,async owner=>owner,accept)).toBe(true);
  expect(await accept({...captured.entry,files:[{path:"other/x",kind:"directory",mode:493}]})).toBe(false);

 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
