import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import law from "./🧫️fixtures/rust.json" with {type:"json"};
import {encodeStoreReceiptV1,recordStoreContentV1,parseStoreReceiptV1,verifyStoreReceiptV1} from "../🟨️.mjs";

test("Rust locators require one scoped reader and never alter a receipt on refusal",async()=>{
 const root=mkdtempSync(join(tmpdir(),"rust-receipt-")),file=join(root,"receipt.json"),env={SEMIO_TASK_RECEIPT:file,SEMIO_TASK_PROJECT:"fixture",SEMIO_TASK_TARGET:"build"},db=new Database(":memory:");
 try{
  const dir=join(root,...law.locator.split("/"));mkdirSync(dir,{recursive:true});writeFileSync(join(dir,"artifact"),law.contents);
  await recordStoreContentV1({workspaceRoot:root,environment:env,paths:[dir]});const before=readFileSync(file,"utf8");let visits=0;
  const reader=async<T>(locator:string,visit:(path:string)=>Promise<T>)=>{visits++;return visit(dir)};
  const oracle=db.query("select ?1 glob 'published/[0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]/prototype' or ?1 glob 'published/[0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]/release' as ok");
  for(const path of law.invalid){expect((oracle.get(path) as {ok:number}).ok).toBe(0);await expect(recordStoreContentV1({workspaceRoot:root,environment:env,rustPaths:[path],rustReader:reader})).rejects.toThrow();expect(visits).toBe(0);expect(readFileSync(file,"utf8")).toBe(before)}
  expect((oracle.get(law.locator) as {ok:number}).ok).toBe(1);
  await expect(recordStoreContentV1({workspaceRoot:root,environment:env,rustPaths:[law.locator]})).rejects.toThrow();expect(readFileSync(file,"utf8")).toBe(before);
  await recordStoreContentV1({workspaceRoot:root,environment:{},rustPaths:[law.locator],rustReader:reader});expect(visits).toBe(0);
  await recordStoreContentV1({workspaceRoot:root,environment:env,rustPaths:[law.locator],rustReader:reader});const receipt=parseStoreReceiptV1(readFileSync(file,"utf8"));expect(receipt.entries).toHaveLength(2);expect(receipt.entries.map((row):string=>row.store??"workspace")).toEqual(law.sharedPathStoreOrder);expect(encodeStoreReceiptV1({...receipt,entries:[...receipt.entries].reverse()})).toBe(readFileSync(file,"utf8"));expect((await verifyStoreReceiptV1(root,receipt,"digest",reader)).state).toBe("valid");
  writeFileSync(join(dir,"artifact"),law.tampered);const verdict=await verifyStoreReceiptV1(root,receipt,"digest",reader);expect(verdict.state).toBe("invalid");expect(verdict.findings.some(row=>row.path===law.locator)).toBe(true);
 }finally{db.close();rmSync(root,{recursive:true,force:true})}
});

test("task receipt checking passes the scoped Rust reader and fails closed without it",async()=>{
 const {checkStoreReceiptTasksV1}=await import("../🟦️.ts"),root=mkdtempSync(join(tmpdir(),"rust-task-receipt-")),file=join(root,"receipt.json"),env={SEMIO_TASK_RECEIPT:file,SEMIO_TASK_PROJECT:"fixture",SEMIO_TASK_TARGET:"build"},directory=join(root,...law.locator.split("/"));
 try{mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"artifact"),law.contents);let visits=0;const reader=async<T>(locator:string,visit:(path:string)=>Promise<T>)=>{expect(locator).toBe(law.locator);visits++;return visit(directory);};await recordStoreContentV1({workspaceRoot:root,environment:env,rustPaths:[law.locator],rustReader:reader});const tasks=[{id:"fixture:build",receipt:file}];expect((await checkStoreReceiptTasksV1(root,tasks)).get(tasks[0]!.id)!.state).toBe("invalid");expect((await checkStoreReceiptTasksV1(root,tasks,"digest",reader)).get(tasks[0]!.id)!.state).toBe("valid");expect(visits).toBe(2);}finally{rmSync(root,{recursive:true,force:true});}
});
