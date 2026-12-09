import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./aligned-cap.json" with {type:"json"};
import corpus from "./🔣️.json" with {type:"json"};
import {nativeImageLaneSizingV1} from "../🟦️.ts";
import {nativeImageShardSelectV1,nativeImageShardWantBytesV1,type NativeImageShardRuleV1} from "../../🧩️shard/🟦️.ts";

test("volume-scaled lane need fits the aligned shard ceiling",()=>{
 const valid=new Ajv().compile({type:"object",additionalProperties:false,required:["volumeBytes","samples","expectedCapBytes"],properties:{volumeBytes:{type:"integer",minimum:1},samples:{type:"array",minItems:1,items:{type:"integer",minimum:1}},expectedCapBytes:{type:"integer",minimum:1}}});
 expect(valid(fixture)).toBe(true);const db=new Database(":memory:"),GiB=2**30;
 try{const oracle=db.query("SELECT (min(32 * ?1, max(4 * ?1, (?2 * 1200) / 10000)) / ?1) * ?1 AS cap").get(GiB,fixture.volumeBytes) as {cap:number};
 const rule={...corpus.rule,volumeBytes:fixture.volumeBytes} as NativeImageShardRuleV1,sized=nativeImageLaneSizingV1(rule,0,fixture.samples,"darwin");
 expect(oracle.cap).toBe(fixture.expectedCapBytes);expect(nativeImageShardWantBytesV1(sized.rule,sized.needBytes!)).toBe(oracle.cap);
 const choose=(overrides:Record<string,number>={})=>nativeImageShardSelectV1({rule:sized.rule,platform:"darwin",live:new Map(),path:"u/l/pbc2908",hostFreeBytes:100*GiB,...overrides});
 expect(choose()).toMatchObject({kind:"birth",capacityBytes:oracle.cap});
 expect(choose({hostFreeBytes:20*GiB})).toMatchObject({kind:"refused",reason:"host-free"});
 expect(choose({budgetBytes:26*GiB})).toMatchObject({kind:"refused",reason:"budget"});
 expect(choose({hostRoomBytes:26*GiB})).toMatchObject({kind:"refused",reason:"commitment"});
 expect(nativeImageShardSelectV1({rule,platform:"darwin",live:new Map(),path:"u/l/pbc2908",hostFreeBytes:100*GiB})).toMatchObject({kind:"birth"});
 }finally{db.close();}
});
