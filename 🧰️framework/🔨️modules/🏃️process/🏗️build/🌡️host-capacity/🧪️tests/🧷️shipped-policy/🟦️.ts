/** 🧷️ Contract: the host capacity policy the build ships (`🔣️policy.json` of the repository build) satisfies the closed `Policy` definition of the host capacity schema, for our reader and for a third-party validator alike, so a schema that gains a required field never refuses every command until the policy follows. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import schema from "../../🧬️schema/🔣️.json";
import {readHostCapacityPolicyV1} from "../../🟦️.ts";
import {formatHostCapacityV1,softHostReasonV1} from "../../📏️decision/🟦️.ts";

test("the shipped host capacity policy matches the closed Policy definition and names every required swap field",()=>{
 const ajv=new Ajv({strict:false,allErrors:true});ajv.addSchema({$id:"hc",definitions:schema.definitions});
 const valid=ajv.validate({$ref:"hc#/definitions/Policy"},buildPolicy.hostCapacity);
 expect(ajv.errorsText(ajv.errors),"third-party validator").toBe("No errors");
 expect(valid).toBe(true);
 expect(()=>readHostCapacityPolicyV1(buildPolicy.hostCapacity)).not.toThrow();
 const swap=(schema.definitions as any).Policy.properties.swap;
 expect(Object.keys(buildPolicy.hostCapacity.swap).sort()).toEqual([...swap.required].sort());
});

test("the shipped host capacity policy keeps the sampling defaults the framework owns, so the sampler needs no product",()=>{
 const sampling=schema.definitions.SamplingPolicy.const;
 expect(buildPolicy.hostCapacity.pressure).toEqual(sampling.pressure);
 expect(buildPolicy.hostCapacity.memory.compressedReclaimBasisPoints).toBe(sampling.memory.compressedReclaimBasisPoints);
});

test("the directory-only status uses sampled values in both languages and keeps the reason contract closed",()=>{
 const values={available:8192,total:16384,floor:3276,spare:4916,pressure:"normal",swap:0,load:1,files:8000,grants:0,waiters:0};
 expect(formatHostCapacityV1("en","status",values)).toContain("open files 8000; 0 running");
 expect(formatHostCapacityV1("de","status",values)).toContain("offene Dateien 8000; 0 laufen");
 const reason=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Reason"});
 expect(reason("files")).toBe(true);
 expect(reason("attaches")).toBe(true);
 expect(reason("never-heard-of")).toBe(false);
});

test("the shipped policy admits a normal host without an image-count policy",()=>{
 const host={version:1 as const,atMs:1,platform:"darwin" as const,cores:8,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:10,openFilesMaximum:1000,attachedImages:null};
 const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Host"});
 expect(validate(host)).toBe(true);
 expect(softHostReasonV1(readHostCapacityPolicyV1(buildPolicy.hostCapacity),host)).toBeUndefined();
});
