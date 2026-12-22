import {expect,test} from "bun:test";
import {prepareCompilerDeliveryV1} from "../🟦️.ts";

const inner=["rustc"],args=["--crate-name","example"],cwd="/workspace",environment={PATH:"/bin"};
test("an absent owner preserves the ordinary compiler launch",()=>{
 expect(prepareCompilerDeliveryV1(undefined,inner,args,cwd,environment)).toBeUndefined();
});
test("an owner receives the exact launch and controls its delivery",async()=>{
 let request:unknown,child:unknown;
 const owner={prepare(value:unknown){request=value;return{inner:["protected-compiler"],deliver(value:unknown){child=value;return Promise.resolve();}};}};
 const delivery=prepareCompilerDeliveryV1(owner,inner,args,cwd,environment)!;
 expect(request).toEqual({inner,args,cwd,environment});expect(delivery.inner).toEqual(["protected-compiler"]);
 const process={pid:123,exited:Promise.resolve(0),kill:()=>{},stdin:undefined};await delivery.deliver(process);expect(child).toBe(process);
});
test("invalid explicit owner delivery refuses launch",()=>{
 for(const delivery of [undefined,null,{}, {inner:[],deliver:()=>{}},{inner:[""],deliver:()=>{}},{inner:["x"]}])
  expect(()=>prepareCompilerDeliveryV1({prepare:()=>delivery} as never,inner,args,cwd,environment)).toThrow();
});
