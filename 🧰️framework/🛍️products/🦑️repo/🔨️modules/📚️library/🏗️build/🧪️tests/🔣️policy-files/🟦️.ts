/** 🔣️ Contract: every authored section of `🔣️policy.json` passes the closed validator of the module that loads it, and Ajv (a third-party validator) agrees on the same schema, so a migration that changes a schema without the policy fails here and not as a crash loop on the fleet. @see ../../🔣️policy.json @see ../../🌐️remote-execution/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import buildPolicy from "../../🔣️policy.json" with {type:"json"};
import remoteExecutionSchema from "../../🏃️execution/🧬️schema/🌐️remote-execution.json" with {type:"json"};
import remoteCacheSchema from "../../🏃️execution/🧬️schema/🌐️remote-cache.json" with {type:"json"};
import {readRemoteExecutionPolicyV1} from "../../🌐️remote-execution/🟦️.ts";
import {readRemoteCachePolicyV1} from "../../🌐️remote-cache/🟦️.ts";
import {readWorkerPolicyV1} from "../../👷️workers/🟦️.ts";
import {readHostCapacityPolicyV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";

const policy=buildPolicy as unknown as Record<string,unknown>;
const closed=(schema:{$schema?:string;definitions:object},definition:string,value:unknown)=>{const validate=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${definition}`});return {ok:validate(value),errors:JSON.stringify(validate.errors?.[0]??null)};};

test("the authored build policy passes the closed validators the sidecars and the host capacity gate load it through",()=>{
 expect(()=>readRemoteExecutionPolicyV1(policy.remoteExecution)).not.toThrow();
 expect(()=>readRemoteCachePolicyV1(policy.remoteCache)).not.toThrow();
 expect(()=>readWorkerPolicyV1(policy.workers)).not.toThrow();
 expect(()=>readHostCapacityPolicyV1(policy.hostCapacity)).not.toThrow();
});

test("an independent Ajv run over the same schemas accepts the authored policy sections",()=>{
 for(const [schema,definition,value] of [[remoteExecutionSchema,"Policy",policy.remoteExecution],[remoteCacheSchema,"Policy",policy.remoteCache]] as const){const result=closed(schema,definition,value);expect(result.ok,result.errors).toBe(true);}
});

test("the validators are closed: a field the schema does not know, or one it requires and the policy lacks, is refused with its pointer",()=>{
 const extra=structuredClone(policy.remoteExecution) as {server:{refusalScopes:Record<string,unknown>}};extra.server.refusalScopes.noSuchScope=true;
 expect(()=>readRemoteExecutionPolicyV1(extra)).toThrow("Closed remote execution policy required");
 expect(closed(remoteExecutionSchema,"Policy",extra).ok).toBe(false);
 const missing=structuredClone(policy.remoteExecution) as {server:{refusalScopes:Record<string,unknown>}};delete missing.server.refusalScopes[Object.keys(missing.server.refusalScopes)[0]!];
 expect(()=>readRemoteExecutionPolicyV1(missing)).toThrow("Closed remote execution policy required");
});
