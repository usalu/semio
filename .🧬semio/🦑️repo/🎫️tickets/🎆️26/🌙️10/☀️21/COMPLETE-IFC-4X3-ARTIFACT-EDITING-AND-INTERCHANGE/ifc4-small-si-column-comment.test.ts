/** 📐 Preserves admitted SI files that have little geometry and long native comments. */
import {expect, test} from "bun:test";
import {resolve} from "node:path";
import {inchColumnFixture} from "./ifc4-inch-column-fixture.ts";

const directory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io");
const {Ifc4NameOwner}=await import(resolve(directory,"name-owner.ts"));
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
const oversized=(source:string)=>source.replace("\nDATA;","\n/*"+"x".repeat(2_100_000)+"*/\nDATA;");

test("exact native SI depth remains available with a large comment and a small source graph",async()=>{
  const {before}=inchColumnFixture(),source=oversized(before.replace("#1302,#9","#8,#9"));
  expect(new TextEncoder().encode(source).length).toBeGreaterThan(2_097_152);
  const {owner}=Ifc4NameOwner.openSource(source);
  const inspection=await owner.inspectColumnDepth(owner.revision,512n,control);
  expect(inspection.value).toBe("120.");
  expect(inspection.unit).toEqual({kind:"si",scale10:0});
  const edit=await owner.prepareColumnDepth(owner.revision,{product:512n,value:"144."},control);
  expect((await owner.commitColumnDepth(owner.revision,edit.token,control)).value).toBe("144.");
},60000);

test("conversion authority keeps its explicit source byte limit",async()=>{
  const {owner}=Ifc4NameOwner.openSource(oversized(inchColumnFixture().before));
  await expect(owner.inspectColumnDepth(owner.revision,512n,control)).rejects.toThrow("ifc.exact-length.unsupported");
},60000);
