/** 🧰 Checks lexical statement boundaries and actual cancellation in the shared STEP reader. */
import {expect, test} from "bun:test";
import {dirname, resolve} from "node:path";
import cases from "./IFC-STEP-STATEMENT-TAIL-CASES.json";
import pointCases from "./IFC4-RAIL-POINT-SCAN-CASES.json";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any","🚪️io");
const readerPath=resolve(root,"step-reader.ts");
const production=await Bun.file(readerPath).text();
if(!production.includes("async skipSimpleCartesianPoint(")){
  const {updates}=await import("./ifc-standalone-r347-portable.ts");
  const source=updates.get(readerPath);
  if(!source)throw Error("Missing composed STEP reader");
  Bun.plugin({name:"step-tail",setup(builder){
    const match="^"+[...readerPath].map(char=>".*+?^${}()|[]\\"
      .includes(char)?"\\"+char:char).join("")+"$";
    builder.onLoad({filter:new RegExp(match)},()=>({contents:source,loader:"ts",resolveDir:dirname(readerPath)}));
  }});
}
const {IfcStepReader}=await import(readerPath);
const {prepareIfcStepSource}=await import(resolve(root,"step-source.ts"));

test("the lexical tail stops only at the native statement boundary",async()=>{
  for(const tail of cases.valid){
    const original=tail+"\r\n#"+cases.nextId+"=IFCCARTESIANPOINT((0.,0.,0.));";
    const source=await prepareIfcStepSource(original,{});
    const reader=new IfcStepReader(source,{});
    await reader.skipStatementTail("tail");
    const result=await reader.entity();
    expect(result.id).toBe(BigInt(cases.nextId));
    expect(result.name).toBe("IFCCARTESIANPOINT");
  }
  for(const invalid of cases.invalid){
    const reader=new IfcStepReader(await prepareIfcStepSource(invalid,{}),{});
    await expect(reader.skipStatementTail("tail")).rejects.toThrow();
  }
});

test("a long non-selected statement accepts cancellation before reaching the next record",async()=>{
  const text="("+cases.cancel.token.repeat(cases.cancel.repeat)+"0.);#"+cases.nextId+"=IFCCARTESIANPOINT((0.,0.,0.));";
  const source=await prepareIfcStepSource(text,{});
  const owner=new AbortController();
  const observations:number[]=[];
  const reader=new IfcStepReader(source,{signal:owner.signal,progress:event=>{
    if(event.phase===cases.cancel.phase){observations.push(event.completed);owner.abort();}
  }});
  await expect(reader.skipStatementTail(cases.cancel.phase)).rejects.toThrow("Exchange cancelled");
  expect(observations).toHaveLength(1);
  expect(observations[0]).toBeLessThan(text.indexOf(";"));
});

test("the bounded point path retains the complete reader fallback and value budget",async()=>{
  const text="((12.,-4.25,8.E0));";
  const point=new IfcStepReader(await prepareIfcStepSource(text,{}),{});
  expect(await point.skipSimpleCartesianPoint()).toBe(true);
  expect(point.origin()).toBe(text.length);
  expect(point.values).toBe(4);
  const shallow=new IfcStepReader(await prepareIfcStepSource(text,{}),{maxValues:3});
  expect(await shallow.skipSimpleCartesianPoint()).toBe(false);
  expect(shallow.origin()).toBe(0);
  await expect(shallow.args()).rejects.toThrow("Value limit exceeded");
  const fallbackText="((0."+ "0".repeat(pointCases.overlongLeadingZeroes)+",0.,0.));";
  const overlong=new IfcStepReader(await prepareIfcStepSource(fallbackText,{}),{});
  expect(await overlong.skipSimpleCartesianPoint()).toBe(false);
  expect(overlong.origin()).toBe(0);
  await expect(overlong.args()).rejects.toThrow("Numeric token exceeds admitted code units");
});
