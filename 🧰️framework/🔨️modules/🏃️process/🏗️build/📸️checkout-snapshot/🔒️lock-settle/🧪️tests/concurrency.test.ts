import {expect,test} from "bun:test";
import Ajv from "ajv";
import fixture from "./concurrency.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {settleSnapshotCargoLocksV1} from "../🟦️.ts";

const files=["a/Cargo.toml","a/Cargo.lock","b/Cargo.toml","b/Cargo.lock","c/Cargo.toml","c/Cargo.lock","d/Cargo.toml","d/Cargo.lock","e/Cargo.toml","e/Cargo.lock"];
test("bounded concurrency agrees with the schema and settles every root",async()=>{
 const validate=new Ajv().compile(schema.definitions.Concurrency);
 for(const value of [...fixture.valid,...fixture.invalid]){
  const valid=fixture.valid.includes(value as number);expect(validate(value)).toBe(valid);
  let active=0,peak=0;const seen:string[]=[];
  const result=settleSnapshotCargoLocksV1({stage:import.meta.dir,files,signal:new AbortController().signal,memo:false,concurrency:value as number,ensure:async({manifest})=>{active++;peak=Math.max(peak,active);seen.push(manifest);await new Promise(resolve=>setTimeout(resolve,2));active--;return "current";}});
  if(!valid){await expect(result).rejects.toThrow();expect(seen).toHaveLength(0);continue;}
  expect(await result).toEqual([]);expect(peak).toBe(value);expect(seen).toHaveLength(5);
 }
});
