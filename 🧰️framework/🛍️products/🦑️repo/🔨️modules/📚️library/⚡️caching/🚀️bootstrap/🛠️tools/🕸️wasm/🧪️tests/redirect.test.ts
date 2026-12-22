import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./redirect.json" with {type:"json"};
import {binaryenReleaseFetchV1} from "../🟦️.ts";

const source="https://github.com/WebAssembly/binaryen/releases/download/version_130/binaryen-version_130-arm64-macos.tar.gz";
test("Binaryen release allows one HTTPS GitHub asset redirect without credentials",async()=>{
 const calls:{url:string;init:RequestInit|undefined}[]=[],signal=new AbortController().signal;
 const ask=(async(input:RequestInfo|URL,init?:RequestInit)=>{calls.push({url:String(input),init});return calls.length===1?new Response(null,{status:302,headers:{location:cases[0]!.location}}):new Response("archive");}) as typeof fetch;
 expect(await (await binaryenReleaseFetchV1(source,signal,ask)).text()).toBe("archive");
 expect(calls.map(row=>new URL(row.url).origin)).toEqual(["https://github.com","https://release-assets.githubusercontent.com"]);
 expect(calls.map(row=>row.init?.redirect)).toEqual(["manual","error"]);
 expect(calls.every(row=>row.init?.signal===signal&&!row.init?.headers)).toBe(true);
});
test("Binaryen release rejects untrusted, missing, or repeated redirects",async()=>{
 using oracle=new Database(":memory:");
 for(const row of cases){
  const origin=row.location?new URL(row.location).origin:"";
  const expected=oracle.query("select ?1 = ?2 accepted").get(origin,"https://release-assets.githubusercontent.com") as {accepted:number};
  expect(Boolean(expected.accepted)).toBe(row.accepted);
  if(row.accepted)continue;
  const location=row.location;
  let calls=0;const ask=(async()=>{calls++;return new Response(null,{status:302,headers:location?{location}:{}});}) as typeof fetch;
  await expect(binaryenReleaseFetchV1(source,new AbortController().signal,ask)).rejects.toThrow();expect(calls).toBe(1);
 }
 let calls=0;const ask=(async()=>{calls++;if(calls===1)return new Response(null,{status:302,headers:{location:"https://release-assets.githubusercontent.com/a"}});throw Error("redirect refused");}) as typeof fetch;
 await expect(binaryenReleaseFetchV1(source,new AbortController().signal,ask)).rejects.toThrow();expect(calls).toBe(2);
});
