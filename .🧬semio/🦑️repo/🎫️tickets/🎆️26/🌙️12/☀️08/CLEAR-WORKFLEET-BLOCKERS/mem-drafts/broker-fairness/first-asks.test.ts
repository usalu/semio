import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {firstAsksV1} from "./first-asks.ts";

test("a unit that asked again in the next round keeps its first instant, an admitted one is forgotten, an old row expires",()=>{
 const directory=mkdtempSync(join(tmpdir(),"fa-"));let clock=1000;
 try{
  const first=firstAsksV1(directory,()=>clock,10000);
  expect(first.take("unit-a")).toBe(1000);clock=5000;expect(first.take("unit-a")).toBe(1000);expect(first.take("unit-b")).toBe(5000);
  const next=firstAsksV1(directory,()=>clock,10000);
  expect(next.take("unit-a")).toBe(1000);
  next.release("unit-a");expect(JSON.parse(readFileSync(join(directory,"first-asks.json"),"utf8"))).toEqual({"unit-b":5000});
  clock=20000;expect(firstAsksV1(directory,()=>clock,10000).take("unit-b")).toBe(20000);
  expect(firstAsksV1(undefined,()=>clock,10000).take("x")).toBe(20000);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
