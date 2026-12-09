import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./grow.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {readNativeRepoRecoveryPlanV1,runNativeRepoRecoveryV1,admitsNativeImageDiskRecoveryV1} from "../../🟦️.ts";
import {readElasticGrowArgumentsV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📜️script.ts";
import {createIssuedResourceControlV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {declareLibraryBuildTestEnvelopeV1} from "../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import {withBuildTestInvocationV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";

declareLibraryBuildTestEnvelopeV1({suite:"build-command-line",maximumElapsedMilliseconds:180000});

test("only the exact Rust grow owner bypasses graph planning",async()=>{
 const db=new Database(":memory:"),validate=new Ajv().compile(schema.$defs.GrowRouteCase);
 try{for(const row of cases){
  const oracle=db.query("SELECT json_extract(?1,'$[0]')='run' AND json_extract(?1,'$[1]')='repo-cache-reset:cache-grow-rust' AND (json_array_length(?1)=2 OR (json_array_length(?1)=3 AND json_extract(?1,'$[2]')='--output=stream')) AS accepted").get(JSON.stringify(row.args)) as {accepted:number};
  expect(validate(row)).toBe(true);expect(Boolean(oracle.accepted)).toBe(row.expected);
  const plan=readNativeRepoRecoveryPlanV1(process.cwd(),row.args);expect(plan?.kind==='cache-image'&&plan.target.operation==='grow').toBe(row.expected);
 }
 const args=['run','repo-cache-reset:cache-grow-rust'],plan=readNativeRepoRecoveryPlanV1(process.cwd(),args);
 expect(admitsNativeImageDiskRecoveryV1(process.cwd(),plan,{SEMIO_DISK_RECOVERY_CHILD:'1',SEMIO_DISK_RECOVERY_IMAGE_VOLUME:'{}'},'darwin',()=>({device:1,availableBytes:1,totalBytes:2}))).toBe(false);
 for(const value of [undefined,'0','-1','1.5','9007199254740992','garbage'])expect(()=>readElasticGrowArgumentsV1(['rust'],{SEMIO_IMAGE_GROW_MINIMUM_FREE_BYTES:value})).toThrow();
 expect(readElasticGrowArgumentsV1(['rust'],{SEMIO_IMAGE_GROW_MINIMUM_FREE_BYTES:'23944454144'}).minimumFreeBytes).toBe(23944454144);
 await withBuildTestInvocationV1(async original=>{const control=createIssuedResourceControlV1(original,'test:rust-grow',5000);let called=false;expect(await runNativeRepoRecoveryV1(process.cwd(),args,original,control,{image:async(context,target)=>{called=true;expect(context.invocation).toBe(original);expect(context.control).toBe(control);expect(target).toEqual({operation:'grow',profile:'rust'});}})).toBe(true);expect(called).toBe(true);});
 }finally{db.close();}
});
