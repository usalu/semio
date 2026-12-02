/** 🧾️ A valid foreign packet is a prerequisite miss, never an executable receipt. */
import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
import {encodeCargoProvenanceV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import {inspectCompletedCargoRetainedWorkspaceV1,readCompletedCargoRetainedIndexV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/📦️retention/📥️reading/🟦️.ts";
import {ensureFreshDescriptorEmitterWithV1} from "../../🟦️.ts";

test("a valid foreign packet is rebuilt without closing the artifact task or exposing its origin",async()=>{
 const foreign=resolve("foreign"),current=resolve("current"),origin={version:1 as const,workspace:foreign,mode:"release" as const,manifest:join(foreign,"Cargo.toml"),cwd:foreign,buildDirectory:join(foreign,"build"),targetDirectory:join(foreign,"target"),cargoHome:join(foreign,"cargo")};
 const observation={version:1 as const,manifest:origin.manifest,cwd:foreign,command:"cargo",args:["build"],buildDirectory:origin.buildDirectory,builtAtMs:1,status:0,cancelled:false,observedAtMs:2,units:[{message:{},observedAtMs:2,inputs:[],artifacts:[],depInfo:[]}],buildScripts:[],buildResources:[],compilerResources:[],compilerResourceRoot:null,invocationInputs:[]};
 const receipt=new TextEncoder().encode(await encodeCargoProvenanceV1(observation)),sha256=createHash("sha256").update(receipt).digest("hex"),index=new TextEncoder().encode(JSON.stringify({version:1,origin,receipt:{path:"receipt.json",sha256,bytes:receipt.length},rows:[],files:[]}));
 const db=new Database(":memory:");db.exec("create table expected(kind text, publish integer);insert into expected values('foreign',1),('matching',0)");
 try{
  expect(inspectCompletedCargoRetainedWorkspaceV1(index,receipt,current,"release")).toEqual({kind:"foreign"});
  expect(()=>readCompletedCargoRetainedIndexV1(index,receipt,current,"release")).toThrow("Actual retained compiler origin or unchanged receipt differs");
  expect(inspectCompletedCargoRetainedWorkspaceV1(index,receipt,foreign,"release")).toEqual({kind:"matching"});
  const corrupt=receipt.slice();corrupt[0]=corrupt[0]!^1;expect(()=>inspectCompletedCargoRetainedWorkspaceV1(index,corrupt,current,"release")).toThrow();
  expect(()=>inspectCompletedCargoRetainedWorkspaceV1(index,receipt,current,"prototype")).toThrow();
  let open=true,published=0,executed=0;
  const inspect=async()=>{try{const result=inspectCompletedCargoRetainedWorkspaceV1(index,receipt,current,"release");if(result.kind==="foreign")return {kind:"unreadable" as const,reason:"foreign compiler workspace"};executed++;return {kind:"fresh" as const};}catch(error){open=false;throw error;}};
  expect(await ensureFreshDescriptorEmitterWithV1({inspect,publish:async publish=>{if(!open)throw Error("closed");await publish(async()=>{published++;});},serialize:body=>body(),report:()=>{}})).toBe("built");
  expect(open).toBe(true);expect(executed).toBe(0);expect(published).toBe(db.query<{publish:number},[string]>("select publish from expected where kind=?").get("foreign")!.publish);
 }finally{db.close();}
});
