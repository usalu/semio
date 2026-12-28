import {afterAll,expect,mock,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import fixture from "./🧪️received-cut.json";
import schema from "./🧬️schema/🔣️.json";

const issued = {capabilities:{buildMode:fixture.profile}};
const cut = {sourceDigest:"exact-cut"};
const control = {kind:"received-control"};
const signal = new AbortController().signal;
const calls: unknown[][] = [];
const artifacts={...await import("@semio-tech/repo-lib/artifacts")};
const readingPath=decodeURIComponent(new URL("../👓️reading/🟦️.ts",import.meta.url).pathname);
const reading={...await import("../👓️reading/🟦️.ts")};
afterAll(()=>{mock.module("@semio-tech/repo-lib/artifacts",()=>artifacts);mock.module(readingPath,()=>reading)});
mock.module("@semio-tech/repo-lib/artifacts",()=>({...artifacts,readNativeCallerAuthorityV1:(capabilities:typeof issued.capabilities)=>({original:{buildMode:capabilities.buildMode}})}));
mock.module(readingPath,()=>({
 readReceivedCutPlaygroundSessionV1:async(...args:unknown[])=>{
  calls.push(args);
  if(args[0]!==issued||args[1]!==fixture.variant||args[2]!==cut||args[3]!==control||args[4]!==signal)throw Error("received cut authority required");
  return {session:fixture.session,projection:fixture.projection,sourceCutDigest:cut.sourceDigest};
 },
 readPlaygroundSessionV1:()=>{throw Error("retained reader must not be used")},
 readCutPlaygroundSessionV1:()=>{throw Error("parent cut reader must not be used")},
}));
const {readReceivedCutScopedPluginRosterV1}=await import("./👓️.ts");
test("received cut projection forwards exact authority and yields independently validated roster",async()=>{
 const actual=await readReceivedCutScopedPluginRosterV1(issued as never,fixture.variant,cut as never,control as never,signal);
 const payload={variant:fixture.variant,profile:fixture.profile,plugins:fixture.expected};
 const expected={schema:"semio.playground.scoped-plugin-roster/v1",...payload,revision:createHash("sha256").update(JSON.stringify(payload)).digest("hex")};
 expect(new Ajv({strict:true}).validate(schema,actual)).toBe(true);
 expect(actual).toEqual(expected);
 expect(calls).toEqual([[issued,fixture.variant,cut,control,signal]]);
 await expect(readReceivedCutScopedPluginRosterV1(issued as never,fixture.variant,{} as never,control as never,signal)).rejects.toThrow("received cut authority required");
});
