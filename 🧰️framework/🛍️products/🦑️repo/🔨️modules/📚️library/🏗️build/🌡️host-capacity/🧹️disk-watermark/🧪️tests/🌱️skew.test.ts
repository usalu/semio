/** 🌱️ Contract: the authored disk-watermark policy and its schema are one pair (reading it fills, drops and waives nothing), and the reader keeps an importer alive when the replicated schema and policy file are of two versions (incident g1-m10-491: `"/floor is required"` bricked the repo-mcp stage of four workers while the policy file lagged the schema). A malformed value is still refused with the typed error, and the pair is the one the Rust twin compiles in.
 * @see ../🟦️.ts
 * @see ../../../../../../../../🔨️modules/🧬️schema/✅️validator/🌱️evolution/🟦️.ts */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {evolveToSchemaV1} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/🌱️evolution/🟦️.ts";
import {isRepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {readDiskWatermarkPolicyV1} from "../🟦️.ts";

const copy=():Record<string,unknown>=>JSON.parse(JSON.stringify(policy));
const refusal=(value:unknown)=>{try{readDiskWatermarkPolicyV1(value);return undefined;}catch(error){return error;}};

test("the authored policy and its schema are one pair: reading fills, drops and waives nothing",()=>{
 const evolved=evolveToSchemaV1(schema as never,policy);
 expect([evolved.filled,evolved.dropped,evolved.waived]).toEqual([[],[],[]]);
 expect(readDiskWatermarkPolicyV1(policy).version).toBe(1);
});

test("every property of the root that the policy file lacks is tolerated except the platforms the watermark order is checked on, which is refused typed, and unknown ones are dropped",()=>{
 const properties=Object.keys((schema as {properties:Record<string,unknown>}).properties);
 for(const key of properties){
  const lagging=copy();delete lagging[key];const error=refusal(lagging);
  if(key==="platforms"){expect(isRepoErrorV1(error),key).toBe(true);expect((error as {key:string}).key,key).toBe("build.host-capacity.disk-watermark-policy-invalid");}
  else expect(error,key).toBeUndefined();
 }
 const newer={...copy(),addedByNewerCode:{any:1}};expect(refusal(newer)).toBeUndefined();expect("addedByNewerCode" in (readDiskWatermarkPolicyV1(newer) as object)).toBe(false);
});

test("a malformed value and a broken watermark order are still refused with the typed errors",()=>{
 const wrong=copy();(wrong as {alignBytes:unknown}).alignBytes="large";
 const error=refusal(wrong);expect(isRepoErrorV1(error)).toBe(true);expect((error as {key:string}).key).toBe("build.host-capacity.disk-watermark-policy-invalid");
 const inverted=copy() as {platforms:{darwin:{hard:{bytes:number};soft:{bytes:number}}}};inverted.platforms.darwin.hard.bytes=inverted.platforms.darwin.soft.bytes;
 expect((refusal(inverted) as {key:string}).key).toBe("build.host-capacity.disk-watermark-order-invalid");
});

test("the Rust twin compiles the same policy and schema files in",()=>{
 const rust=readFileSync(new URL("../../💽️disk/🦀️.rs",import.meta.url),"utf8");
 expect(rust).toContain('include_str!("../🧹️disk-watermark/🔣️.json")');expect(rust).toContain('include_str!("../🧹️disk-watermark/🧬️schema/🔣️.json")');
});
