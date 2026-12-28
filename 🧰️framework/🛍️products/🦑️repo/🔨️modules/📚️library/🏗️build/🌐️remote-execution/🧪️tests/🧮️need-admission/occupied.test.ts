import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../../../🏃️execution/🧬️schema/🌐️remote-execution.json";
import {readRemoteExecutionPolicyV1,requireRemoteExecutionShapeV1} from "../../🟦️.ts";
import {RefusalCooldownsV1,type RefusalCooldownPolicyV1} from "../../🗓️scheduler/🧊️cooldown/🟦️.ts";

test("occupied is an admitted request-scoped remote refusal in the actual closed policy",()=>{
 const policy=readRemoteExecutionPolicyV1();
 const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Policy"});
 expect(validate(policy)).toBe(true);
 expect(policy.server.refusalScopes.occupied).toBe("request");
 const malformed=structuredClone(policy) as any;delete malformed.server.refusalScopes.occupied;
 expect(validate(malformed)).toBe(false);
 expect(()=>readRemoteExecutionPolicyV1(malformed)).toThrow();
 expect(()=>requireRemoteExecutionShapeV1("Refusal","occupied","refusal")).not.toThrow();
 const cooldowns=new RefusalCooldownsV1({baseSeconds:2,maximumSeconds:20,factor:2,replicaWaitSeconds:8,revalidateSeconds:1,kindMaximumSeconds:60,scopes:policy.server.refusalScopes as RefusalCooldownPolicyV1["scopes"]},()=>0);
 expect(cooldowns.refuse("worker","occupied",1024)).toBeUndefined();
 expect(cooldowns.blocking("worker",1024)).toEqual([]);
 expect(cooldowns.counts("worker")).toEqual({occupied:1});
});
