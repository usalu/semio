/** 🧪 Synthetic vectors exercise the seed boundary, never actor or Hub authority. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "./native-seed-acceptance.schema.json";
import cases from "./native-seed-acceptance-cases.json";
import {nativeSeedBeforeBV1,validateNativeSeedFactsV1} from "./native-seed-acceptance";

const valid=()=>structuredClone(cases.valid);
const makeOwner=(v=valid())=>({assertCurrent(){},async genesis(){return v.genesis},async insert(){return v.insert},async retype(){return v.wall},async checkpoint(){return v.checkpoint},async source(){return v.source}});

test("schema and independent Ajv agree on the closed structural contract",()=>{
  const validate=new Ajv({strict:true}).compile(schema);
  expect(validate(valid())).toBe(true);
  for(const vector of cases.invalid){
    const v:any=valid(),keys=vector.path.split('.'); let row=v;
    for(const key of keys.slice(0,-1)) row=row[key];
    row[keys.at(-1)!]=vector.value;
    expect(()=>validateNativeSeedFactsV1(v),vector.path).toThrow();
  }
  for(const change of [(v:any)=>delete v.wall.globalId,(v:any)=>v.extra=true,(v:any)=>v.insert.expressId=-1]){
    const v=valid(); change(v);
    expect(validate(v)).toBe(false); expect(()=>validateNativeSeedFactsV1(v)).toThrow();
  }
});

test("pre-B executes ordered owner operations and refuses a retired owner",async()=>{
  const v=valid(),owner=makeOwner(v),signal=new AbortController().signal;
  expect(await nativeSeedBeforeBV1(v.scope,owner,signal)).toEqual(v);
  let live=true;
  await expect(nativeSeedBeforeBV1(v.scope,{...owner,assertCurrent(){if(!live)throw Error('retired')},async insert(){live=false;return v.insert}},signal)).rejects.toThrow('retired');
  let calls=0;
  await expect(nativeSeedBeforeBV1(v.scope,{...owner,async genesis(){return {...v.genesis,scope:{...v.scope,spaceId:'foreign'}}},async insert(){calls++;return v.insert}},signal)).rejects.toThrow('genesis');
  expect(calls).toBe(0);
});

test("cancellation retires a stalled owner result",async()=>{
  const v=valid(),owner=makeOwner(v),control=new AbortController(),entered=Promise.withResolvers<void>();
  const result=nativeSeedBeforeBV1(v.scope,{...owner,async genesis(){entered.resolve();return new Promise<never>(()=>{})}},control.signal);
  await entered.promise; control.abort(Error('cancelled'));
  await expect(result).rejects.toThrow('cancelled');
});
