import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {sourceCutProgressV1} from "../🟦️.ts";
import fixture from "./progress.json" with {type:"json"};

test("source progress throttles work and flushes the latest checkpoint",async()=>{
 expect(new Ajv().validate({type:"object",required:["version","interval","samples","expected"],properties:{version:{const:1},interval:{const:1000},samples:{type:"array",items:{type:"array",minItems:3,maxItems:3}},expected:{type:"array",items:{type:"string"}}},additionalProperties:false},fixture)).toBe(true);
 let clock=0;const actual:string[]=[],progress=sourceCutProgressV1(()=>{},async command=>{actual.push(command.replace("dev:playground:source-cut:",""));},()=>clock);
 for(const [time,phase,files] of fixture.samples){clock=time as number;progress.report(phase as "copy"|"seal"|"verify",files as number);await Promise.resolve();await Promise.resolve();await Promise.resolve();await Promise.resolve();}
 await progress.finish();const db=new Database(":memory:");try{const expected=db.query("select value from json_each(?)").all(JSON.stringify(fixture.expected)) as {value:string}[];expect(actual).toEqual(expected.map(row=>row.value));}finally{db.close();}
});

test("source progress bounds slow publication and preserves failure and cancellation",async()=>{
 let release!:()=>void,checks=0;const seen:string[]=[],stop=new AbortController(),reason=Error("cancelled");
 const progress=sourceCutProgressV1(()=>{checks++;stop.signal.throwIfAborted();},async command=>{seen.push(command);if(seen.length===1)await new Promise<void>(resolve=>{release=resolve;});},()=>2000);
 progress.report("copy",1);await Promise.resolve();for(let i=2;i<=10000;i++)progress.report("copy",i);expect(seen).toHaveLength(1);release();await progress.finish();expect(seen).toEqual(["dev:playground:source-cut:copy:1","dev:playground:source-cut:copy:10000"]);expect(checks).toBeGreaterThan(10000);
 const failed=sourceCutProgressV1(()=>{},async()=>{throw reason;});failed.report("verify",1);await expect(failed.finish()).rejects.toBe(reason);
 stop.abort(reason);expect(()=>progress.report("copy",10001)).toThrow(reason);
});
