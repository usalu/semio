import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createPressureCheckpointsV2,pressureCheckpointV2} from "../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "./timeline.json";

const host={totalMegabytes:16384,availableMegabytes:160,swapUsedMegabytes:3200,swapOutMegabytesPerSecond:160,compressedMegabytes:4000,pressure:"critical" as const,swapFreeMegabytes:1000,swapVolumeFreeMegabytes:4000};
const sample=(atMs:number,level:"calm"|"guard"|"danger",trigger:string|null)=>({atMs,host,decision:{level,trigger,hold:level!=="calm"},subjects:[],grants:[],rows:[]});

test("pressure transitions follow the independent SQLite schedule and closed slot schema",async()=>{
 const written:{path:string;record:any}[]=[],checkpoint=createPressureCheckpointsV2("/fixture","proof",async(path,text)=>{written.push({path,record:JSON.parse(text)});}),db=new Database(":memory:"),policy=schema.definitions.PressureCheckpointPolicy.const;
 try{let previous="calm",trigger:string|null=null,last=-policy.bucketMilliseconds,expected=0;for(const row of fixture.samples){const sql=db.query("select case when ?1='calm' then ?2<>'calm' else ?1<>?2 or ?3 is not ?4 or ?5-?6>=?7 end as record").get(row.level,previous,row.trigger,trigger,row.offset,last,policy.bucketMilliseconds) as {record:number};expect(Boolean(sql.record)).toBe(row.record);checkpoint(sample(90000+row.offset,row.level as never,row.trigger) as never);if(row.record){last=row.offset;expected++;}previous=row.level;trigger=row.trigger;await Bun.sleep(0);}expect(written).toHaveLength(expected);const check=new Ajv({strict:true,allowUnionTypes:true}).compile({definitions:schema.definitions,$ref:"#/definitions/PressureCheckpoint"});for(const {path,record}of written){expect(check(record)).toBe(true);expect(path).toBe(`/fixture/${policy.prefix}-${Math.floor(record.atMs/policy.bucketMilliseconds)%policy.buckets}-${record.level}.json`);expect(Buffer.byteLength(JSON.stringify(record))).toBeLessThanOrEqual(policy.maximumBytes);}}finally{db.close();}
});

test("pending writes coalesce by level and failures do not block later checkpoints",async()=>{
 let release!:()=>void;const blocked=new Promise<void>(done=>{release=done;}),seen:any[]=[];let calls=0;
 const checkpoint=createPressureCheckpointsV2("/fixture","proof",async(_path,text)=>{calls++;seen.push(JSON.parse(text));if(calls===1){await blocked;throw Error("unavailable");}});
 const quiet=(result:Promise<void>)=>result.catch(()=>undefined);quiet(checkpoint(sample(90000,"guard","available") as never));quiet(checkpoint(sample(91000,"danger","critical") as never));quiet(checkpoint(sample(92000,"danger","swap") as never));quiet(checkpoint(sample(93000,"calm",null) as never));await Promise.resolve();expect(calls).toBe(1);release();await Bun.sleep(10);expect(seen.map(row=>[row.level,row.atMs])).toEqual([["guard",90000],["danger",92000],["calm",93000]]);
});

test("checkpoint preserves the bounded observation interval without inventing boot identity",()=>{const check=new Ajv({strict:true,allowUnionTypes:true}).compile({definitions:schema.definitions,$ref:"#/definitions/PressureCheckpoint"}),record=pressureCheckpointV2({...sample(90000,"danger","critical"),startedAtMs:89980} as never,"proof");expect(check(record)).toBe(true);expect((record as any).startedAtMs).toBe(89980);expect((record as any).bootAtMs).toBeUndefined();for(const start of [0,90001]){const bad=pressureCheckpointV2({...sample(90000,"danger","critical"),startedAtMs:start} as never,"proof");expect((bad as any).startedAtMs).toBeUndefined();expect(check(bad)).toBe(true);}});
