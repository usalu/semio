import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {dirname} from "node:path";
import rows from "./🔣️.json" with {type:"json"};
import parents from "./🏠️parent.json" with {type:"json"};
import capacities from "./📐️capacity.json" with {type:"json"};
import receipts from "./🧾️receipt.json" with {type:"json"};
import reopen from "./📐️reopen.json" with {type:"json"};
import childCases from "./🌱️child.json" with {type:"json"};
import {openRepositoryDarwinRustPartitionV1,selectDarwinRustCapacityV1,recoverDarwinRustCapacityV1,selectDarwinRustSetupChildV1} from "../🟦️.ts";
import * as roleScope from "../../../../../../../🏗️build/🧰️tool-setup/🎯️role-scope/🟦️.ts";

test("existing Rust geometry is recovered only from matching bounded receipts",()=>{
 const db=new Database(":memory:");try{for(const row of reopen){const declared=103080263680,minimum=5369757696,parent=typeof row.parent==="number"?row.parent:null,child=typeof row.child==="number"?row.child:null;const oracle=db.query("select case when ?1 is null or ?1-2097152<?2 or ?1-2097152>?3 or ?4='bad' or (?5 is not null and ?5<>?1-2097152) then null else ?1-2097152 end as n").get(parent,minimum,declared,row.child===null?"bad":"ok",child) as {n:number|null};let actual:number|null;try{actual=recoverDarwinRustCapacityV1(row.parent as number|null|"missing",row.child as number|null|"missing",declared,minimum);}catch{actual=null;}expect(actual,row.id).toBe(row.expected);expect(actual,row.id).toBe(oracle.n);}}finally{db.close();}
});

test("setup creates only an absent child and refuses partial or mismatched children",()=>{
 const db=new Database(":memory:");try{for(const row of childCases){const oracle=db.query("select case when ?1='missing' and ?2=0 then 'create' when ?3=10737418240 then 'existing' else null end as result").get(row.receipt,Number(row.exists),typeof row.receipt==="number"?row.receipt:null) as {result:string|null};let actual:string|null;try{actual=selectDarwinRustSetupChildV1(row.receipt as number|null|"missing",row.exists,10737418240);}catch{actual=null;}expect(actual,row.id).toBe(row.expected);expect(actual,row.id).toBe(oracle.result);}}finally{db.close();}
});

test("the partition owner accepts the exact Rust toolchain setup original",async()=>{
 const source=ts.createSourceFile("partition.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=source.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="birthRepositoryDarwinRustPartitionV1");if(!node)throw Error("Original setup owner required");const code=ts.transpileModule(node.getText(source).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,marker=Error("authenticated");
 const bindings={process:{platform:"darwin"},requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},readIssuedScriptProcessEnvelopeV1:()=>({capabilities:{}}),readNativeCallerAuthorityV1:()=>({role:"build-orchestration",repositoryRoot:"/workspace",original:{arguments:["repo","tools","setup","toolchains","rust"]}}),...roleScope,requirePersistentNestedOwnerV1:()=>()=>{},parentOptionsV1:()=>{throw marker;}};
 const birth=Function(...Object.keys(bindings),code+";return birthRepositoryDarwinRustPartitionV1;")(...Object.values(bindings));await expect(birth({},{})).rejects.toBe(marker);
});

test("fresh Rust capacity preserves Native admission and hard disk watermarks",()=>{
 const db=new Database(":memory:");try{for(const row of capacities){const quote=db.query("select min(?1, ((?2-?3-?4-2097152)/1048576)*1048576) as n").get(row.declared,row.free,row.hard,row.initial) as {n:number};const expected=quote.n>=row.minimum?quote.n:null;expect(expected,row.id).toBe(row.expected);const {free,hard,initial,declared,minimum}=row;expect(selectDarwinRustCapacityV1({free,hard,initial,declared,minimum}),row.id).toBe(expected);}}finally{db.close();}
});

test("the generic partition resolver reads only its own pinned capacity",()=>{
 const source=ts.createSourceFile("receipt.ts",readFileSync(new URL("../../../../📦️budget/📌️receipt/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=source.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="pinnedPartitionCapacityV1");if(!node)throw Error("Original receipt resolver required");const code=ts.transpileModule(node.getText(source).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of receipts){
  const directory="/scope/m/r",declared=103080263680;
  const read=(candidate:string)=>{expect(candidate).toBe(directory);return row.receipt;};
  const resolve=Function("readPartitionReceiptBytesV1",code+";return pinnedPartitionCapacityV1;")(read);
  const expected=db.query("select case when typeof(?1)='integer' then ?1 else ?2 end as capacity").get(row.receipt,declared) as {capacity:number};
  expect(resolve(directory,declared),row.id).toBe(row.expected);
  expect(expected.capacity,row.id).toBe(row.expected);
 }}finally{db.close();}
});

test("first-run parent creation is private and refuses foreign or replaced directories",()=>{
 const source=ts.createSourceFile("partition.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=source.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="prepareDarwinRustParentDirectoryV1");if(!node)throw Error("Original parent preparer required");
 const code=ts.transpileModule(node.getText(source).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of parents){let exists=row.exists,changed=false,created=0;const stat=(home:boolean)=>({isDirectory:()=>true,isSymbolicLink:()=>!home&&row.linked,uid:BigInt(home?501:row.owner),mode:BigInt(home?448:row.mode),dev:1n,ino:BigInt(home?10:changed?12:11)}),bindings={dirname,process:{getuid:()=>501},checkResourceLeaseControl:()=>{},lstatSync:(path:string)=>stat(path==="/home/u"),mkdirSync:(_path:string,options:{mode:number})=>{expect(options.mode).toBe(448);if(exists)throw Object.assign(Error("exists"),{code:"EEXIST"});exists=true;created++;}};
  const prepare=Function(...Object.keys(bindings),code+";return prepareDarwinRustParentDirectoryV1;")(...Object.values(bindings));let accepted=true;try{const recheck=prepare("/home/u/.sr/hash",{});changed=row.changed;recheck();}catch{accepted=false;}
  const oracle=db.query("select ?1=501 and (?2 & 63)=0 and ?3=0 and ?4=0 as accepted").get(row.owner,row.mode,Number(row.linked),Number(row.changed)) as {accepted:number};expect(accepted,row.id).toBe(row.accepted);expect(accepted,row.id).toBe(Boolean(oracle.accepted));expect(created,row.id).toBe(row.exists?0:1);
 }}finally{db.close();}
});

test("existing parent recovery never births a parent or child and closes child first",async()=>{
 const source=ts.createSourceFile("partition.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=source.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="openRepositoryDarwinRustPartitionV1");if(!node)throw Error("Original opener required");
 const code=ts.transpileModule(node.getText(source).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of rows){const events:string[]=[],controller=new AbortController(),control={signal:controller.signal},parent={close:async()=>{events.push("parent-close");}},image={};
  const bindings={existingOptionsV1:()=>({declaration:{directory:"/scope/m/r",leaseDirectory:"/lease",filesystemBytes:1,capacityBytes:2},options:{}}),openExistingParentV1:async()=>{events.push("mounted");if(row.parent==="foreign")throw Error("foreign");if(row.parent!=="mounted")events.push("maintenance");if(row.parent==="absent")throw Error("Existing Native image required");return parent;},requireExistingChildGeometryV1:()=>{},requirePersistentNestedOwnerV1:()=>async(_parent:unknown,_input:unknown,mode:string,body:(image:unknown,control:unknown)=>Promise<void>)=>{events.push("child-"+mode);if(!row.child)throw Error("Existing child required");try{return await body(image,control);}finally{events.push("child-close");}}};
  const open=Function(...Object.keys(bindings),code+";return openRepositoryDarwinRustPartitionV1;")(...Object.values(bindings));let accepted=true;try{const selected=await open("/workspace",control);expect(selected.image).toBe(image);if("cancel" in row&&row.cancel){controller.abort();await new Promise<void>(done=>setTimeout(done,0));expect(events.slice(-2)).toEqual(["child-close","parent-close"]);}await selected.close();}catch{accepted=false;}
  const oracle=db.query("select ?1 in ('mounted','inactive') and ?2=1 as accepted").get(row.parent,Number(row.child)) as {accepted:number};expect(accepted,row.id).toBe(row.accepted);expect(accepted,row.id).toBe(Boolean(oracle.accepted));expect(events.filter(value=>value==="mounted"||value==="maintenance"),row.id).toEqual(row.modes);if(row.accepted)expect(events.slice(-2),row.id).toEqual(["child-close","parent-close"]);if(row.parent==="mounted"&&!row.child)expect(events.at(-1)).toBe("parent-close");
 }}finally{db.close();}
});


test("missing nested compiler owner refuses before image or lease admission",async()=>{
 try{await openRepositoryDarwinRustPartitionV1("unused",{} as never);throw Error("owner was unexpectedly admitted");}catch(error){expect((error as {code?:string}).code).toBe("SEMIO_NATIVE_NESTED_OWNER_UNAVAILABLE");}
});

test("existing parent requests remounting custody from the native owner",()=>{
 const source=ts.createSourceFile("partition.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=source.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="openExistingParentV1");if(!node)throw Error("Existing parent owner required");
 const code=ts.transpileModule(node.getText(source),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,options={directory:"/existing"};let observed:unknown[]=[];
 const open=Function("openPersistentNativeExistingImageV1",code+";return openExistingParentV1;")((...args:unknown[])=>{observed=args;return options;});
 expect(open(options)).toBe(options);expect(observed).toEqual([options,"remounting"]);
});
