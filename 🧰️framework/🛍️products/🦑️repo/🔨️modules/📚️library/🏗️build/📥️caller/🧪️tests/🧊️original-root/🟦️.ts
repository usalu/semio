/** 🧊️ Contract: the native owner command issued from a build caller of a command snapshot names the original checkout, so the Cargo network grant and every same-checkout check accept it; a refusal names all three paths in English and German (rows in `./🔣️.json`, independent `path.relative` oracle and Ajv). */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative} from "node:path";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import nativeSchema from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧬️schema/🔣️.json";
import {cargoExecutionSchemaV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️execution/🟦️.ts";
import {BundleScript,ScriptRouter,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {renderRepoErrorV1,isRepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1,issueBuildTaskEnvironmentV1} from "../../🟦️.ts";
import {callerSourceCommandArgumentsV1,callerSourcePathV1,readNativeCallerAuthorityV1,requireNativeCallerCheckoutV1,sameCallerCheckoutV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {nativeOwnerWorkspaceEnvironmentV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/🌱️environment/🟦️.ts";

const base=realpathSync(mkdtempSync(join(tmpdir(),"owner-original-root-"))),roots:Record<string,string>={live:join(base,"live"),snapshot:join(base,"lane"),other:join(base,"other")};
for(const path of Object.values(roots)){mkdirSync(path,{recursive:true});writeFileSync(join(path,"Cargo.toml"),'[package]\nname="owner"\nversion="0.0.0"\n');}
const resolveToken=(token:string):string=>{const[head,...rest]=token.split("/");return join(roots[head!]!,...rest);};
afterAll(()=>rmSync(base,{recursive:true,force:true}));

test("the native owner command of a snapshot caller carries its original checkout into the Cargo network grant law",async()=>{
 const admit=new Ajv({strict:true}).addSchema(cargoExecutionSchemaV1).compile(nativeSchema);
 for(const row of fixture.rows){
  const root=roots[row.root]!,environment:Record<string,string>={SEMIO_BUILD_MODE:"prototype"};
  if(row.receipt){const file=join(base,"receipt.json");writeFileSync(file,JSON.stringify({version:1,digest:fixture.digest,liveRoot:roots.live,snapshotRoot:roots.snapshot}));environment.SEMIO_SOURCE_SNAPSHOT=fixture.digest;environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT=file;}
  const caller=createNativeBuildCallerCapabilitiesV1(root,["run","a:b"],"nx",environment);
  expect(caller.originalRoot??null,row.id).toBe(row.originalRoot===null?null:roots[row.originalRoot]!);
  const parent=createScriptProcessEnvelope({version:1,owner:"owner-original-root",maximumElapsedMilliseconds:60000},caller,Date.now());
  await withScriptProcessEnvelope(parent,async invocation=>{
   const issued=JSON.parse(issueBuildTaskEnvironmentV1(root,invocation,{nativeOwnerCommand:fixture.command} as never,[],environment).SEMIO_SCRIPT_PROCESS_INVOCATION!).capabilities;
   expect(admit(issued),row.id+JSON.stringify(admit.errors)).toBe(true);expect(issued.repositoryRoot).toBe(root);expect(issued.originalRoot??null,row.id).toBe(row.originalRoot===null?null:roots[row.originalRoot]!);
   const authority=readNativeCallerAuthorityV1(issued),held=[root,roots[row.originalRoot??row.root]!];
   expect(authority.role).toBe("native-owner-command");expect(authority.originalRoot,row.id).toBe(held[1]);
   for(const[token,same]of Object.entries(row.same)as[string,boolean][]){
    const path=resolveToken(token),outcome=(()=>{try{requireNativeCallerCheckoutV1(authority,path,"orchestration.cargo-network-workspace-refused");return undefined;}catch(error){return error;}})();
    expect(outcome===undefined,row.id+" "+token).toBe(same);expect(held.some(held=>relative(held,path)===""),row.id+" oracle "+token).toBe(same);
    if(!same){expect(isRepoErrorV1(outcome)).toBe(true);for(const language of["en","de"]){const text=renderRepoErrorV1(outcome as never,language);for(const named of[path,authority.repositoryRoot,authority.originalRoot])expect(text,row.id+" "+language).toContain(named);}}
   }
  });
 }
});

test("an issued live owner command routed from a pinned implementation uses its original workspace",async()=>{
 const root=roots.live!,lane=roots.snapshot!,environment:Record<string,string>={SEMIO_BUILD_MODE:"prototype"};
 const caller=createNativeBuildCallerCapabilitiesV1(root,["run","shell:typegen"],"nx",environment);
 const parent=createScriptProcessEnvelope({version:1,owner:"owner-pinned-script",maximumElapsedMilliseconds:60000},caller,Date.now());
 const saved=process.env.SEMIO_WORKSPACE_ROOT;
 try{
  const envelope=await withScriptProcessEnvelope(parent,async invocation=>{
   const command={...fixture.command,arguments:[join(lane,"shell","📜️script.ts"),"typegen"]};
   const wire=issueBuildTaskEnvironmentV1(root,invocation,{nativeOwnerCommand:command} as never,[],environment);
   return JSON.parse(wire.SEMIO_SCRIPT_PROCESS_INVOCATION!);
  });
  const childEnvironment=nativeOwnerWorkspaceEnvironmentV1(envelope.capabilities,root,{SEMIO_WORKSPACE_ROOT:lane,EXAMPLE:"kept"});
  expect(childEnvironment).toEqual({SEMIO_WORKSPACE_ROOT:root,EXAMPLE:"kept"});
  expect(()=>nativeOwnerWorkspaceEnvironmentV1(envelope.capabilities,roots.other!,{})).toThrow("original-native-caller-workspace-required");
  process.env.SEMIO_WORKSPACE_ROOT=childEnvironment.SEMIO_WORKSPACE_ROOT;
  await withScriptProcessEnvelope(envelope,async child=>{
   let observed="";
   class Probe extends BundleScript{run(){observed=this.repoRoot;requireNativeCallerCheckoutV1(readNativeCallerAuthorityV1(this.invocation.capabilities),observed,"orchestration.cargo-network-workspace-refused");}}
   await new ScriptRouter(join(lane,"shell"),lane).register("typegen",Probe).run(["typegen"],child);
   expect(observed).toBe(root);
  });
 }finally{if(saved===undefined)delete process.env.SEMIO_WORKSPACE_ROOT;else process.env.SEMIO_WORKSPACE_ROOT=saved;}
});

/** 🧊️ A native owner retains the snapshot caller while the compiler artifact remains in its machine checkout. */
test("a semio task issues its native owner from the caller source and retains its exact command and machine target",async()=>{
 const live=roots.live!,snapshot=roots.snapshot!,file=join(base,"source-receipt.json"),environment:Record<string,string>={SEMIO_BUILD_MODE:"prototype",SEMIO_SOURCE_SNAPSHOT:fixture.digest,SEMIO_SOURCE_SNAPSHOT_RECEIPT:file};
 writeFileSync(file,JSON.stringify({version:1,digest:fixture.digest,liveRoot:live,snapshotRoot:snapshot}));
 const caller=createNativeBuildCallerCapabilitiesV1(snapshot,["run","a:b"],"semio",environment),parent=createScriptProcessEnvelope({version:1,owner:"semio-owner-source",maximumElapsedMilliseconds:60000},caller,Date.now());
 await withScriptProcessEnvelope(parent,async invocation=>{
  const source=callerSourcePathV1(invocation.capabilities,live),command={...fixture.command,arguments:[join(live,"owner","📜️script.ts"),"test"]},issued=issueBuildTaskEnvironmentV1(source,invocation,{nativeOwnerCommand:command} as never,[],environment),owner=JSON.parse(issued.SEMIO_SCRIPT_PROCESS_INVOCATION!).capabilities;
  expect(source).toBe(snapshot);expect(owner.repositoryRoot).toBe(snapshot);expect(owner.originalRoot).toBe(live);expect(owner.command).toEqual(command);expect(sameCallerCheckoutV1(owner,snapshot)).toBe(true);expect(sameCallerCheckoutV1(owner,roots.other!)).toBe(false);expect(owner.artifactDirectory).toBe(caller.native.artifactDirectory);expect(issued.CARGO_TARGET_DIR).toBe(caller.native.artifactDirectory);expect(owner.artifactDirectory.startsWith(live+"/")).toBe(true);
  const mapped=callerSourceCommandArgumentsV1(owner,command.program,command.arguments);expect(mapped).toEqual([join(snapshot,"owner","📜️script.ts"),"test"]);expect(owner.command).toEqual(command);expect(callerSourceCommandArgumentsV1(owner,command.program,[join(roots.other!,"📜️script.ts"),owner.artifactDirectory])).toEqual([join(roots.other!,"📜️script.ts"),owner.artifactDirectory]);
 });
});
