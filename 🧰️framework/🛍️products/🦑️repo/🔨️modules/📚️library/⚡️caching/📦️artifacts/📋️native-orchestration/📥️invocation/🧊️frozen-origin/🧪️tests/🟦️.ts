/** 🧊️ Contract: the identity of a command snapshot reaches the original-workspace law through the issued capabilities of the caller and never through the environment of the process that checks (language-agnostic cases in `./🔣️.json`, independent oracle `./🐍️.py` over path components). */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {fileURLToPath} from "node:url";
import fixture from "./🔣️.json" with {type:"json"};
import {frozenOriginOfV1,ownedWorkspaceOfV1,sameCheckoutRootsV1} from "../🟦️.ts";
import {callerOriginalRootV1,callerRepositoryRootV1,readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../🟦️.ts";
import Ajv from "ajv";
import nxFixture from "../../../../../🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/🧫️fixtures/📥️native-caller.json" with {type:"json"};
import nxCallerSchema from "../../../../../🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧬️schema/📥️native-caller.json" with {type:"json"};
import {createNativeNxCallerCapabilitiesV1} from "../../../📥️caller/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../../🏗️build/📥️caller/🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),base=realpathSync(mkdtempSync(join(tmpdir(),"frozen-origin-"))),roots:Record<string,string>={live:join(base,"live"),snapshot:join(base,"lane"),other:join(base,"other"),"snapshot-other":join(base,"lane-other")};
for(const path of Object.values(roots))mkdirSync(path,{recursive:true});
const oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(here,"🐍️.py"),join(here,"🔣️.json"),base]).stdout.toString()) as {origins:Record<string,string|null>;ownership:Record<string,string|null>;checkout:Record<string,boolean>};
const resolveToken=(token:string):string=>{const[head,...rest]=token.split("/");return head==="."?base:join(roots[head]!,...rest);};
afterAll(()=>rmSync(base,{recursive:true,force:true}));

test("a receipt vouches only for its own snapshot root and the content digest of its environment",()=>{
 const file=join(base,"receipt.json"),digest=fixture.digest,receipts:Record<string,()=>Record<string,string>|undefined>={
  valid:()=>(writeFileSync(file,JSON.stringify({version:1,digest,liveRoot:roots.live,snapshotRoot:roots.snapshot})),{SEMIO_SOURCE_SNAPSHOT:digest,SEMIO_SOURCE_SNAPSHOT_RECEIPT:file}),
  "foreign-digest":()=>(writeFileSync(file,JSON.stringify({version:1,digest:"sha256:"+"d".repeat(64),liveRoot:roots.live,snapshotRoot:roots.snapshot})),{SEMIO_SOURCE_SNAPSHOT:digest,SEMIO_SOURCE_SNAPSHOT_RECEIPT:file}),
  "no-marker":()=>(writeFileSync(file,JSON.stringify({version:1,digest,liveRoot:roots.live,snapshotRoot:roots.snapshot})),{SEMIO_SOURCE_SNAPSHOT_RECEIPT:file}),
  "no-receipt-variable":()=>({SEMIO_SOURCE_SNAPSHOT:digest}),
  missing:()=>({SEMIO_SOURCE_SNAPSHOT:digest,SEMIO_SOURCE_SNAPSHOT_RECEIPT:join(base,"missing.json")}),
  broken:()=>(writeFileSync(file,"{broken"),{SEMIO_SOURCE_SNAPSHOT:digest,SEMIO_SOURCE_SNAPSHOT_RECEIPT:file}),
  "without-roots":()=>(writeFileSync(file,JSON.stringify({version:1,digest})),{SEMIO_SOURCE_SNAPSHOT:digest,SEMIO_SOURCE_SNAPSHOT_RECEIPT:file}),
 };
 for(const row of fixture.origins)expect(frozenOriginOfV1(resolveToken(row.candidate),receipts[row.receipt]!()!)??null,row.id).toBe(oracle.origins[row.id]!);
});

test("the original-workspace law follows the roots of the issued caller alone",()=>{
 const saved={marker:process.env.SEMIO_SOURCE_SNAPSHOT,receipt:process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT};
 delete process.env.SEMIO_SOURCE_SNAPSHOT;delete process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT;
 try{for(const row of fixture.ownership){const owned=ownedWorkspaceOfV1({root:resolveToken(row.root),original:resolveToken(row.original)},resolveToken(row.workspace));expect(owned??null,row.id).toBe(oracle.ownership[row.id]!);}}
 finally{for(const[key,value]of[["SEMIO_SOURCE_SNAPSHOT",saved.marker],["SEMIO_SOURCE_SNAPSHOT_RECEIPT",saved.receipt]]as const){if(value===undefined)delete process.env[key];else process.env[key]=value;}}
});

test("capabilities name the original checkout of a snapshot caller and refuse every other shape",()=>{
 for(const row of fixture.capabilities){
  const value=JSON.parse(JSON.stringify(row.value,(key,item)=>typeof item==="string"&&["live","snapshot"].includes(item)&&["workspaceRoot","originalRoot"].includes(key)?resolveToken(item):item));
  if(row.original===null)expect(()=>callerOriginalRootV1(value),row.id).toThrow();
  else{expect(callerOriginalRootV1(value),row.id).toBe(roots[row.original]!);expect(callerRepositoryRootV1(value),row.id).toBe(value.workspaceRoot);}
 }
});

test("one law names the same checkout for a snapshot caller, its original and a live caller, and refuses every foreign path",()=>{
 const saved={marker:process.env.SEMIO_SOURCE_SNAPSHOT,receipt:process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT};
 delete process.env.SEMIO_SOURCE_SNAPSHOT;delete process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT;
 try{
  for(const row of fixture.checkout){
   const value=JSON.parse(JSON.stringify(row.value,(key,item)=>typeof item==="string"&&["workspaceRoot","originalRoot"].includes(key)?resolveToken(item):item)),path=resolveToken(row.path);
   expect(sameCallerCheckoutV1(value,path),row.id).toBe(oracle.checkout[row.id]!);
   expect(sameCheckoutRootsV1({root:callerRepositoryRootV1(value),original:callerOriginalRootV1(value)},path+"/"),row.id+" (unnormalized)").toBe(oracle.checkout[row.id]!);
  }
 }finally{for(const[key,value]of[["SEMIO_SOURCE_SNAPSHOT",saved.marker],["SEMIO_SOURCE_SNAPSHOT_RECEIPT",saved.receipt]]as const){if(value===undefined)delete process.env[key];else process.env[key]=value;}}
});

test("the native build caller issued inside a snapshot answers the same law through its authority, as the Cargo network grant needs",()=>{
 const file=join(base,"issued-receipt.json");writeFileSync(file,JSON.stringify({version:1,digest:fixture.digest,liveRoot:roots.live,snapshotRoot:roots.snapshot}));
 for(const row of fixture.checkout){
  const held=row.value as {workspaceRoot:string;originalRoot?:string},environment=held.originalRoot===undefined?{}:{SEMIO_SOURCE_SNAPSHOT:fixture.digest,SEMIO_SOURCE_SNAPSHOT_RECEIPT:file};
  const caller=createNativeBuildCallerCapabilitiesV1(resolveToken(held.workspaceRoot),["run","a:b"],"repo",environment);
  expect(sameCallerCheckoutV1(readNativeCallerAuthorityV1(caller).original,resolveToken(row.path)),row.id).toBe(oracle.checkout[row.id]!);
 }
});

test("the original checkout stays in every closed capability a snapshot caller reaches the same-checkout law through",()=>{
 const admitCaller=new Ajv({strict:true}).compile(nxCallerSchema),independent=(held:string[],path:string)=>held.some(root=>relative(root,path)==="");
 for(const row of nxFixture.originalRootCases){
  const environment:Record<string,string>={};
  if(row.receipt){const file=join(base,"nx-"+row.id+".json");writeFileSync(file,JSON.stringify({version:1,digest:fixture.digest,...row.receipt}));environment.SEMIO_SOURCE_SNAPSHOT=fixture.digest;environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT=file;}
  const selected=["run",nxFixture.selected],caller=createNativeNxCallerCapabilitiesV1(row.root,["nx",...selected],selected,environment),held=[row.root,row.originalRoot??row.root];
  expect((caller as {originalRoot?:string}).originalRoot??null,row.id).toBe(row.originalRoot);expect(admitCaller(caller),row.id+JSON.stringify(admitCaller.errors)).toBe(true);
  const owner={version:1,buildMode:caller.buildMode,repositoryRoot:row.root,...row.originalRoot===null?{}:{originalRoot:row.originalRoot},codeRoot:row.root,artifactDirectory:caller.native.artifactDirectory,command:{kind:"native-owner-command",manifest:"a/Cargo.toml",workingDirectory:"a",program:"repo",arguments:["x"]},transport:caller.native.transport,child:caller.native.child,network:caller.native.network};
  for(const[kind,value]of[["caller",caller],["owner",owner]]as const){
   const authority=readNativeCallerAuthorityV1(value);expect(authority.role,row.id).toBe(kind==="caller"?"build-orchestration":"native-owner-command");expect(authority.originalRoot,row.id+" "+kind).toBe(held[1]);
   for(const[path,same]of Object.entries(row.same)as[string,boolean][]){expect(sameCallerCheckoutV1(authority.original,path),row.id+" "+kind+" "+path).toBe(same);expect(independent(held,path),row.id+" oracle "+path).toBe(same);}
  }
  expect(()=>readNativeCallerAuthorityV1({...owner,originalRoot:"relative/live"}),row.id).toThrow();expect(()=>readNativeCallerAuthorityV1({...caller,originalRoot:"relative/live"}),row.id).toThrow();
 }
});
