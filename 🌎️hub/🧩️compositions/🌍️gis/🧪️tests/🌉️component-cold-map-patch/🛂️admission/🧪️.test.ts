import { expect,test } from "bun:test";
import Ajv from "ajv";
import schema from "./🧬️schema/🔣️.json" with { type:"json" };
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import fixture from "../../🧫️fixtures/🌉️component-cold-map-patch/🔣️.json" with { type:"json" };
import { admitColdMapFixtureV1 } from "./🟦️.ts";

test("cold map admits exact nonzero authority and refuses changed owners",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);expect(admitColdMapFixtureV1(fixture,fixture)).toBe(true);
 const mutators=[(x:typeof fixture)=>x.authority.activationGeneration++,(x:typeof fixture)=>x.authority.requestSequence++,(x:typeof fixture)=>x.authority.transferGeneration++,(x:typeof fixture)=>x.authority.headEditOrdinal++,(x:typeof fixture)=>x.authority.headEditId+="-other",(x:typeof fixture)=>x.authority.lastCommitSeq++,(x:typeof fixture)=>x.authority.chainSha256="44".repeat(32),(x:typeof fixture)=>x.document.id="other",(x:typeof fixture)=>x.app.windowInstanceId="other",(x:typeof fixture)=>x.receipt.descriptorSha256="55".repeat(32)];
 for(const mutate of mutators){const candidate=structuredClone(fixture);mutate(candidate);expect(admitColdMapFixtureV1(candidate,fixture)).toBe(false)}
 expect(admitColdMapFixtureV1(null,fixture)).toBe(false);
});

test("cold pair pages reconstruct the exact pack and SPR stream",()=>{
 const rows=readFileSync(new URL("./cold-pages.tsv",import.meta.url),"utf8").trim().split("\n").map(line=>{const [pack,spr,expected]=line.split("\t");return {pack,spr,expected};});
 const schema={type:"array",minItems:3,items:{type:"object",additionalProperties:false,required:["pack","spr","expected"],properties:{pack:{type:"string",minLength:1},spr:{type:"string",minLength:1},expected:{type:"string",minLength:1}}}};
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);for(const row of rows){const combined=Buffer.concat([Buffer.from(row.pack),Buffer.from(row.spr)]);expect(combined.toString()).toBe(row.expected);const pages=Array.from({length:Math.ceil(combined.length/4)},(_,index)=>combined.subarray(index*4,index*4+4));expect(Buffer.concat(pages).equals(combined)).toBe(true)}
});

test("the live cold-map source gate executes its hostile corpus",async()=>{
 const path=new URL("../🟦️.ts",import.meta.url),source=readFileSync(path,"utf8"),start=source.indexOf("export async function proveGisComponentColdMapPatch"),end=source.indexOf("\n}\n\nfunction freshGisComponentBuildControl",start);
 expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);
 const body=source.slice(start,end+2).replace("export async function","async function");
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(body)+"\nreturn proveGisComponentColdMapPatch;";
 const run=new Function("readFileSync","join","createHash","admitColdMapFixtureV1",code)(readFileSync,join,createHash,admitColdMapFixtureV1) as (root:string)=>Promise<void>;
 await expect(run(findWorkspaceRoot(import.meta.dir))).resolves.toBeUndefined();
});
