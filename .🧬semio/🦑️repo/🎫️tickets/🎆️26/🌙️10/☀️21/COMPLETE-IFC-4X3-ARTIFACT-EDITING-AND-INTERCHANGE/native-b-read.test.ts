/** 🧪 Synthetic vectors test B linkage without asserting Hub authority. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "./native-b-read.schema.json";
import cases from "./native-b-read-cases.json";
import seeds from "./native-seed-acceptance-cases.json";
import {observeNativeBReadV1,validateNativeBReadV1} from "./native-b-read";
const seed=()=>structuredClone(seeds.valid);
const read=()=>{const v=seed();return {checkpoint:v.checkpoint,source:v.source}};
const owner=(value=read())=>({assertCurrent(){},async read(){return value}});
test("neutral vectors reject changed B evidence and Ajv independently checks structure",()=>{
  const validate=new Ajv({strict:true}).compile(schema);
  expect(validate(read())).toBe(true);
  validateNativeBReadV1(seed(),read());
  for(const vector of cases.invalid){
    const value:any=read(),keys=vector.path.split(".");let row=value;
    for(const key of keys.slice(0,-1)) row=row[key];
    row[keys.at(-1)!]=vector.value;
    expect(()=>validateNativeBReadV1(seed(),value),vector.path).toThrow();
  }
  for(const change of [(v:any)=>delete v.source.globalId,(v:any)=>v.extra=true,(v:any)=>v.checkpoint.frontier.chain_hash.pop()]){
    const value=read();change(value);expect(validate(value)).toBe(false);expect(()=>validateNativeBReadV1(seed(),value)).toThrow();
  }
});
test("both owners remain live across observation and publication",async()=>{
  const signal=new AbortController().signal;
  expect(await observeNativeBReadV1(seed(),owner(),owner(),signal)).toEqual(read());
  let live=true;
  await expect(observeNativeBReadV1(seed(),{assertCurrent(){if(!live)throw Error("A retired")}}, {...owner(),async read(){live=false;return read()}},signal)).rejects.toThrow("A retired");
  await expect(observeNativeBReadV1(seed(),owner(),{...owner(),async read(){throw Error("B retired")}},signal)).rejects.toThrow("B retired");
});
test("cancellation rejects a stalled B read and its late completion",async()=>{
  const control=new AbortController(),entered=Promise.withResolvers<void>(),late=Promise.withResolvers<ReturnType<typeof read>>();
  const result=observeNativeBReadV1(seed(),owner(),{...owner(),async read(){entered.resolve();return late.promise}},control.signal);
  await entered.promise;control.abort(Error("cancelled"));
  await expect(result).rejects.toThrow("cancelled");late.resolve(read());
});
