import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import cases from"./🔣️remount.json" with{type:"json"};
import{requirePersistentRemountV1}from"../🟦️.ts";
import{requireNativePlatformChildV1}from"../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import{readFileSync}from"node:fs";
import{createHash}from"node:crypto";
import{dirname}from"node:path";
import proofCases from"./🔣️remount-proof.json" with{type:"json"};
import dataCases from"./🔣️remount-data.json" with{type:"json"};

test("plain observations cannot authorize persistent data device changes",()=>{
 const db=new Database(":memory:");try{for(const row of cases){const token=row.capability==="missing"?undefined:Object.freeze({root:"/state",dev:2}),oracle=db.query("SELECT 0 AS accepted").get()as{accepted:number};let accepted=true;try{requirePersistentRemountV1(token as never,"/state",2,{} as never);}catch{accepted=false;}expect(accepted,row.name).toBe(Boolean(oracle.accepted));expect(accepted,row.name).toBe(row.accepted);}}finally{db.close();}
});

test("plain objects cannot supply parent-child image custody",()=>{
 expect(()=>requireNativePlatformChildV1({} as never,{} as never,{} as never)).toThrow("Exact canonical Native image required");
});

test("the actual data preparation retains the original directory on the admitted child",async()=>{
 const source=readFileSync(new URL("../📂️data/🟦️.ts",import.meta.url),"utf8"),verify=source.slice(source.indexOf("function verifyDirectory("),source.indexOf("\n/** 🔎️")),start=source.indexOf("export async function preparePersistentDataDirectoryV1"),end=source.indexOf("\n/** 🧷️",start),code=new Bun.Transpiler({loader:"ts"}).transformSync(verify+"\n"+source.slice(start,end).replace(/^export /u,"")),db=new Database(":memory:");
 try{for(const row of dataCases){const proof={},bound={dev:row.oldDev,ino:row.oldIno},allocation={phase:row.committed?"committed":"reserved"},root="/state",control={},stats=(ino:number)=>({dev:row.newDev,ino,isDirectory:()=>true,isSymbolicLink:()=>false});
  const names=["requireIssuedResourceControlV1","checkResourceLeaseControl","requireNativeImageMetadataV1","requireMaterializedPathV1","resolve","observe","join","policy","bindingName","readPersistentStateRecordV1","allocation","binding","requirePersistentRemountV1","prepared"];
  const run=new Function(...names,code+";return preparePersistentDataDirectoryV1")(()=>{},()=>{},()=>{},(x:string)=>x,(x:string)=>x,async(path:string)=>path===root?stats(2):path.includes(".transfer.")?undefined:stats(row.newIno),(...parts:string[])=>parts.join("/"),{dataDirectory:"data"},"binding.json",async(path:string)=>path.endsWith(".new")?undefined:new Uint8Array([1]),()=>{},()=>bound,(value:unknown)=>{if(value!==proof)throw Error("no proof");},new WeakMap());let accepted=true;try{await run(root,allocation,control,{},row.proof?proof:undefined);}catch{accepted=false;}
  const oracle=db.query("SELECT ?1=?2 AND (?3=?4 OR (?5=1 AND ?6=1)) AS ok").get(row.oldIno,row.newIno,row.oldDev,row.newDev,row.proof?1:0,row.committed?1:0)as{ok:number};expect(accepted,row.name).toBe(Boolean(oracle.ok));expect(accepted,row.name).toBe(row.expected);
 }}finally{db.close();}
});

test("the actual private issuer accepts only a verified original child across boots",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("async function withPersistentRemountV1"),end=source.indexOf("\ntype Binding=",start),code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end)),db=new Database(":memory:");
 try{for(const row of proofCases){
  const bytes=new TextEncoder().encode(JSON.stringify({dev:1,ino:42,size:100,bootSession:"old"})),digest=createHash("sha256").update(bytes).digest("hex"),original={receipt:row.receipt?digest:"bad",dev:1,ino:42,size:100},parent={root:"/parent",recheck:async()=>{}},child={root:"/child",image:"/parent/child/fixed.dir",maximumPhysicalBytes:1000,recheck:async()=>{}},control={signal:new AbortController().signal};let entered=false;
  const witness={initialState:row.state,receiptSha256:digest,backing:{dev:"2",ino:row.backing?"42":"43",size:100},root:{dev:"3",ino:"5"}};
  const names=["requireNativePlatformChildV1","checkResourceLeaseControl","createHash","readNativeBootSessionV1","dirname","captureMountedNativeImagePublicationV1","lstat","remountScopes"];
  const scopes=new WeakMap<object,{live:boolean}>();let token:object|undefined;
  const run=new Function(...names,code+";return withPersistentRemountV1")(()=>{if(!row.parent)throw Error("foreign");},()=>{},createHash,async()=>row.boot,dirname,async()=>witness,async(path:string)=>path===child.image?{dev:2,ino:42,size:100}:path===child.root?{dev:3,ino:5}:{dev:2},scopes);
  try{await run(parent,child,control,original,bytes,async(value:object)=>{entered=true;token=value;expect(scopes.get(value)?.live).toBe(true);});}catch{}
  const oracle=db.query("SELECT ?1='new' AND ?2='mounted' AND ?3=1 AND ?4=1 AND ?5=1 AS ok").get(row.boot,row.state,row.receipt?1:0,row.backing?1:0,row.parent?1:0)as{ok:number};expect(entered,row.name).toBe(Boolean(oracle.ok));expect(entered,row.name).toBe(row.accepted);if(token)expect(scopes.get(token)?.live).toBe(false);
 }}finally{db.close();}
});
