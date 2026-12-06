import {expect, test} from "bun:test";
import {isIP} from "node:net";
import {parseRemoteExecutionArgumentsV1,remoteExecutionTextV1} from "../../../⌨️command/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("the retained parser agrees with the neutral cancellation vectors",()=>{
 for(const item of fixture.cases){
  if("error" in item){
   expect(()=>parseRemoteExecutionArgumentsV1(["cancel",...item.argv])).toThrow();
   continue;
  }
  const plan=parseRemoteExecutionArgumentsV1(["cancel",...item.argv]);
  expect(plan.values.target).toBe(item.target);
  expect(plan.values["--join"]).toBe(item.join);
  expect(plan.values["--lang"]).toBe("language" in item?item.language:undefined);
 }
 expect(remoteExecutionTextV1("en","error.target")).not.toBe(remoteExecutionTextV1("de","error.target"));
});

test("only literal numeric loopback endpoints have local wire authority",()=>{
 const accepts=(value:string)=>{
  const url=new URL(value),host=url.hostname.replace(/^\[|\]$/gu,"");
  return url.protocol==="http:"&&url.pathname==="/"&&url.username===""&&url.password===""&&url.search===""&&url.hash===""
   &&Number(url.port)>0&&isIP(host)>0&&["127.0.0.1","::1"].includes(host);
 };
 for(const value of fixture.eligible)expect(accepts(value)).toBe(true);
 for(const value of fixture.retained)expect(accepts(value)).toBe(false);
});
