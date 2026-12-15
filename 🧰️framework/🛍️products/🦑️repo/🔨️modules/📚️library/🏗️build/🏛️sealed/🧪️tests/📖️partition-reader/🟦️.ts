/** 📖️ Contract: a reader of the partition store never waits for, and never fails because of, a writer. The pin of a running command is read with a plain read (no write transaction, no schema statement), so a writer that holds the store for seconds (a collection, a publication under load) cannot keep it from starting the sealed door; a pin whose owner ended is reported as gone and left for the next writer to remove. Checked with two real processes: one holds the write lock, the other reads.
 * @see ../../🔀️partition/📌️retention/🟦️.ts `readPartitionPinV1` */
import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{Database}from"bun:sqlite";
import{partitionGroupV1,readPartitionPinV1,withPartitionStoreV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{sealedPolicyV1}from"../../🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const pointer=(entry:string)=>({version:1 as const,entry,digest:"a".repeat(64),loader:"b".repeat(64),bytes:1,files:1,promotedAtMs:1,previous:[]});
const world=()=>{const root=mkdtempSync(join(tmpdir(),"partition-reader-"));roots.push(root);withPartitionStoreV1(root,sealedPolicyV1,()=>undefined);return{root,file:join(root,...sealedPolicyV1.cacheDirectory.split("/"),"partition.sqlite")};};
const insertPin=(file:string,token:string,pid:number)=>{const db=new Database(file);try{db.exec("PRAGMA busy_timeout=5000");db.run("INSERT INTO pins(token,pid,value) VALUES(?,?,?)",[token,pid,JSON.stringify(partitionGroupV1(pointer("door"),[pointer("kernel")]))]);}finally{db.close();}};
const holder=(file:string,milliseconds:number)=>Bun.spawn([process.execPath,"-e",`const {Database}=require("bun:sqlite");const d=new Database(${JSON.stringify(file)});d.exec("PRAGMA busy_timeout=5000");d.exec("BEGIN IMMEDIATE");console.log("held");setTimeout(()=>{d.exec("ROLLBACK");d.close();},${milliseconds});`],{stdout:"pipe"});
const reader=(root:string,token:string)=>{
 const script=join(root,"reader.ts");
 writeFileSync(script,`import{readPartitionPinV1}from${JSON.stringify(fileURLToPath(new URL("../../🔀️partition/📌️retention/🟦️.ts",import.meta.url)))};import{sealedPolicyV1}from${JSON.stringify(fileURLToPath(new URL("../../🟦️.ts",import.meta.url)))};const began=Date.now();let outcome:Record<string,unknown>;try{const group=readPartitionPinV1(${JSON.stringify(root)},${JSON.stringify(token)},sealedPolicyV1);outcome={found:group!==undefined,entry:group?.door.entry??null};}catch(error){outcome={error:String((error as Error).message??error)};}console.log(JSON.stringify({...outcome,milliseconds:Date.now()-began}));`);
 return Bun.spawn([process.execPath,script],{stdout:"pipe",stderr:"pipe"});
};

test("a reader of a pin neither waits for nor fails behind a writer that holds the store for seconds (two processes)",async()=>{
 const{root,file}=world();insertPin(file,"live-pin",process.pid);
 const writing=holder(file,4000);
 try{
  await writing.stdout.getReader().read();
  const reading=reader(root,"live-pin"),text=await new Response(reading.stdout).text(),errors=await new Response(reading.stderr).text();await reading.exited;expect(errors).toBe("");
  const outcome=JSON.parse(text.trim().split("\n").pop()!);
  expect(outcome.error).toBeUndefined();expect(outcome.found).toBe(true);expect(outcome.entry).toBe("door");
  expect(outcome.milliseconds,"the writer still holds the store").toBeLessThan(2000);
 }finally{writing.kill();}
},30_000);

test("a pin whose owner ended reads as gone, also while a writer holds the store, and the row is left for the next writer",async()=>{
 const{root,file}=world();insertPin(file,"dead-pin",2147483646);
 const writing=holder(file,3000);
 try{
  await writing.stdout.getReader().read();
  const reading=reader(root,"dead-pin"),outcome=JSON.parse((await new Response(reading.stdout).text()).trim().split("\n").pop()!);
  expect(outcome.found).toBe(false);expect(outcome.milliseconds).toBeLessThan(2000);
 }finally{writing.kill();}
 await writing.exited;
 const db=new Database(file,{readonly:true});try{expect((db.query("SELECT count(*) AS n FROM pins WHERE token='dead-pin'").get() as{n:number}).n).toBe(1);}finally{db.close();}
 expect(readPartitionPinV1(root,"dead-pin",sealedPolicyV1)).toBeUndefined();
 expect(readPartitionPinV1(root,"absent-pin",sealedPolicyV1)).toBeUndefined();
 expect(readPartitionPinV1(mkdtempSync(join(tmpdir(),"partition-none-")),"x",sealedPolicyV1),"no store at all").toBeUndefined();
});
