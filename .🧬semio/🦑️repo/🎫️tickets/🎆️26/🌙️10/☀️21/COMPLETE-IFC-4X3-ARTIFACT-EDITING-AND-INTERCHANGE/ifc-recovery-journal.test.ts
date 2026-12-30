import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv/dist/2020";
import vectors from "./ifc-recovery-journal-cases.json";
import schema from "./ifc-recovery-journal.schema.json";
test("neutral recovery vectors are valid and SQLite preserves exact-head lifecycle",()=>{
 expect(new Ajv({strict:true}).compile(schema)(vectors)).toBe(true);
 const db=new Database(":memory:");
 db.exec("CREATE TABLE sessions (id TEXT PRIMARY KEY, state TEXT NOT NULL, head INTEGER); CREATE TABLE batches (session TEXT NOT NULL, id TEXT NOT NULL, first INTEGER NOT NULL, count INTEGER NOT NULL, UNIQUE(session,id));");
 const apply=db.transaction((row:typeof vectors[number])=>{
  const current=db.query("SELECT state, head FROM sessions WHERE id = ?").get("s") as {state:string;head:number}|null;
  if(row.action==="first"){
   if(current)return current.state==="retired"?"retired":"conflict";
   db.query("INSERT INTO sessions VALUES (?, ?, ?)").run("s","live",row.commands!.length);
   db.query("INSERT INTO batches VALUES (?, ?, ?, ?)").run("s",row.batchId!,1,row.commands!.length);return "commit";
  }
  if(!current||current.state!=="live"||current.head!==row.expected)return "conflict";
  if(row.action==="discard"){db.query("UPDATE sessions SET state='retired',head=NULL WHERE id=?").run("s");db.query("DELETE FROM batches WHERE session=?").run("s");return "commit";}
  if(db.query("SELECT 1 FROM batches WHERE session=? AND id=?").get("s",row.batchId!))return "duplicate";
  db.query("INSERT INTO batches VALUES (?, ?, ?, ?)").run("s",row.batchId!,current.head+1,row.commands!.length);
  db.query("UPDATE sessions SET head=? WHERE id=?").run(current.head+row.commands!.length,"s");return "commit";
 });
 try{for(const row of vectors){expect(apply(row)).toBe(row.result);const state=db.query("SELECT head FROM sessions WHERE id=?").get("s") as {head:number|null}|null;expect(state?.head??null).toBe(row.head);}}finally{db.close();}
});
test("recovery input captures the original immutable command batch",async()=>{
 const {captureRecoveryAppend}=await import("./ifc-recovery-journal.ts");
 const ref={sessionId:"s",sourceId:"source",generation:"g"},commands=[{kind:"set",id:7n,value:"one"}];
 const captured=captureRecoveryAppend(ref,null,{id:"b",commands},{version:1,edition:"IFC4X3_ADD2",filename:"model.ifc",source:new Blob(["original"]),commands:[]});
 commands[0]!.value="changed";
 expect((captured.batch.commands[0] as any).value).toBe("one");expect((captured.batch.commands[0] as any).id).toBe(7n);
});

test("first-write validation and writer lease fail before opening storage",async()=>{
 const {appendRecovery,captureRecoveryAppend,RECOVERY_MAX_BATCH}=await import("./ifc-recovery-journal.ts");
 const ref={sessionId:"s",sourceId:"source",generation:"g"},seed={version:1 as const,edition:"IFC4" as const,filename:"model.ifc",source:new Blob(["x"]),commands:[]},batch={id:"b",commands:["edit"]};
 expect(()=>captureRecoveryAppend(ref,null,batch)).toThrow("recovery.invalid-seed");
 expect(()=>captureRecoveryAppend(ref,null,{id:"b",commands:[]},seed)).toThrow("recovery.invalid-batch");
 expect(()=>captureRecoveryAppend(ref,null,{id:"b",commands:Array(RECOVERY_MAX_BATCH+1).fill("x")},seed)).toThrow("recovery.invalid-batch");
 expect(()=>captureRecoveryAppend({...ref,extra:true},null,batch,seed)).toThrow("recovery.invalid-ref");
 const controller=new AbortController();controller.abort();
 await expect(appendRecovery(ref,null,batch,seed,controller.signal)).rejects.toThrow();
 await expect((appendRecovery as any)(ref,null,batch,seed)).rejects.toThrow("recovery.missing-writer-lease");
});

test("SQLite newest-first tuple cursor survives removal of boundary row",()=>{
 const db=new Database(":memory:");try{
  db.exec("CREATE TABLE listing (id TEXT PRIMARY KEY, updated INTEGER NOT NULL); INSERT INTO listing VALUES ('a', 100),('b', 100),('c', 99);");
  const page=db.query("SELECT id,updated FROM listing ORDER BY updated DESC,id DESC LIMIT 1").all() as {id:string;updated:number}[];
  expect(page).toEqual([{id:"b",updated:100}]);
  db.query("DELETE FROM listing WHERE id=?").run(page[0]!.id);
  expect(db.query("SELECT id,updated FROM listing WHERE updated < ? OR (updated = ? AND id < ?) ORDER BY updated DESC,id DESC LIMIT 2").all(100,100,"b")).toEqual([{id:"a",updated:100},{id:"c",updated:99}]);
 }finally{db.close();}
});

test("blocked database initialization reports failure without a transaction",async()=>{
 const {appendRecovery}=await import("./ifc-recovery-journal.ts");
 const prior=Object.getOwnPropertyDescriptor(globalThis,"indexedDB");let transactions=0;
 Object.defineProperty(globalThis,"indexedDB",{configurable:true,value:{open(){const request:any={};queueMicrotask(()=>request.onblocked?.());return request;},transaction(){transactions++;}}});
 try{
  const ref={sessionId:"s",sourceId:"source",generation:"g"},seed={version:1 as const,edition:"IFC4" as const,filename:"model.ifc",source:new Blob(["x"]),commands:[]};
  await expect(appendRecovery(ref,null,{id:"b",commands:["edit"]},seed,new AbortController().signal)).rejects.toThrow("recovery.blocked");
  expect(transactions).toBe(0);
 }finally{if(prior)Object.defineProperty(globalThis,"indexedDB",prior);else delete (globalThis as any).indexedDB;}
});
