/** 🧪 Exercises the actual worker read body with a ticket-only guarded virtual projection. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./ifc-mounted-frontier-cases.json";
import schema from "./ifc-mounted-frontier-cases.schema.json";
import {mountedFrontierVirtualV1} from "./ifc-mounted-frontier-virtual.ts";
import {sameOriginalFrontier} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🪪️original-frontier/🟦️.ts";
const file="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📌️document-check-in/🟦️.ts";
const owner={scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c"},frontier={document_id:"d",head_edit_ordinal:1,head_edit_id:"e",last_commit_seq:2,chain_hash:Array(32).fill(3)};
function runtime(source:string,get:()=>unknown){const js=new Bun.Transpiler({loader:"ts",target:"bun"}).transformSync(mountedFrontierVirtualV1(source));return new Function("artifactState","sameOriginalFrontier","DOCUMENT_CHECK_IN_QUIESCENCE_MS","DOCUMENT_CHECK_IN_POLL_MS",js+";return captureMountedFrontierV1;")(get,sameOriginalFrontier,15_000,1) as (request:typeof owner,current:()=>boolean,signal:AbortSignal)=>Promise<typeof frontier|null>;}
const state=()=>({closed:false,openClientInstanceId:"c",frontier:structuredClone(frontier),status:{remote:{kind:"live"}},pendingBatches:new Map(),outbox:[],pendingMutations:[],executionTargetLease:{live:true,assertBrowserActorCurrent(){}},browserActorReservation:{suspended:false}});
test("actual worker body is guarded and refuses foreign, retired or cancelled captures",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);const source=await Bun.file(file).text();
 for(const row of cases.cases){let value=state(),lookups=0;const controller=new AbortController();if(row.name==="wrong-client")value.openClientInstanceId="x";if(row.name==="retired-lease")value.executionTargetLease.live=false;if(row.name==="suspended")value.browserActorReservation.suspended=true;if(row.name==="cancelled")controller.abort();
 const capture=runtime(source,()=>{lookups++;return row.name==="replaced-state"&&lookups>1?state():value});const answer=await capture(owner,()=>true,controller.signal);expect(answer!==null).toBe(row.expected);if(answer){expect(answer).toEqual(frontier);expect(answer).not.toBe(value.frontier);answer.chain_hash[0]=99;expect(value.frontier.chain_hash[0]).toBe(3);}}
 expect(()=>mountedFrontierVirtualV1(source.replace("async function acknowledgedDocumentHeadV1","async function changedHead"))).toThrow();
});
test("actual pending-owner wait refuses cancellation, state replacement and new pending work",async()=>{
 const source=await Bun.file(file).text();for(const kind of ["cancel","replace","busy"]){let value=state();value.pendingBatches.set(1,1);const controller=new AbortController(),capture=runtime(source,()=>value);const pending=capture(owner,()=>true,controller.signal);if(kind==="cancel")controller.abort();if(kind==="replace")value=state();if(kind==="busy"){value.pendingBatches.clear();value.pendingMutations.push(1 as never);controller.abort();}expect(await pending).toBeNull();}
});
