import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./🧬️identity.json";
import {watchDescendantsV1,cancelDescendantsV1} from "../🟨️.mjs";
test("only the same observed descendants may be signalled",async()=>{
 const schema={type:"object",required:["root","table","births","current","expected"],properties:{root:{type:"integer"},table:{type:"array"},births:{type:"object"},current:{type:"object"},expected:{type:"array"}},additionalProperties:false};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 let reads:any=fixture.births;const read=(pid:number)=>reads[pid]??"unknown";
 const watcher=watchDescendantsV1(fixture.root,100000,()=>fixture.table,read);watcher.sample();watcher.stop();
 reads=fixture.current;const signals:any[]=[];
 const left=await cancelDescendantsV1(watcher.seen,0,read,"linux",(_pid:number,_signal:string)=>signals.push(_pid));
 expect(signals).toEqual(fixture.expected.concat(fixture.expected));expect(left).toEqual(fixture.expected);
});

test("rechecks immediately before each signal and excludes reused identities",async()=>{
 const seen=new Map([[900001,{pid:900001,startMs:1000}]]);let count=0;const read=()=>++count===1?1000:2000;const signals:number[]=[];
 expect(await cancelDescendantsV1(seen,0,read,"linux",pid=>signals.push(pid))).toEqual([]);
 expect(signals).toEqual([]);
});

test("keeps an orphan identity and never replaces it with a later occupant",async()=>{
 let table=[[900001,900000]],birth=1000;const watcher=watchDescendantsV1(900000,100000,()=>table,()=>birth);
 watcher.sample();table=[];birth=2000;watcher.sample();watcher.stop();
 const signals:number[]=[];expect(await cancelDescendantsV1(watcher.seen,0,()=>birth,"win32",pid=>signals.push(pid))).toEqual([]);expect(signals).toEqual([]);
});
