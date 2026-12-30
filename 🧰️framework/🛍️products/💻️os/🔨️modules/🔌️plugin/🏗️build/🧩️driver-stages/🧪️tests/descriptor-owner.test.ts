import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {resolve} from "node:path";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {componentDescriptorCargoOwnersV1} from "../🟦️.ts";
import {DESCRIPTOR_EMITTER_MANIFEST_V1,descriptorEmitterCargoArgumentsV1} from "../../../🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import fixture from "./descriptor-owner.json" with {type:"json"};

test("descriptor owner selection matches the independent case oracle",()=>{
 const schema={type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",minItems:4,items:{type:"object",required:["enabled","duplicate","count"],additionalProperties:false,properties:{enabled:{type:"boolean"},duplicate:{type:"boolean"},count:{type:"integer",minimum:0,maximum:1}}}}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");
 try { for(const row of fixture.cases){
  const root="/repo",manifest=resolve(root,DESCRIPTOR_EMITTER_MANIFEST_V1),args=descriptorEmitterCargoArgumentsV1("release");
  const existing=row.duplicate?[{manifest,arguments:args}]:[];
  const actual=componentDescriptorCargoOwnersV1(root,"release",row.enabled,existing);
  const expected=db.query("select case when ?1 or ?2 then 1 else 0 end as count").get(row.enabled,row.duplicate) as {count:number};
  expect(actual).toHaveLength(expected.count);expect(actual).toHaveLength(row.count);
  if(actual.length){expect(actual[0]!.manifest).toBe(manifest);expect(actual[0]!.arguments).toEqual(args);}
 }} finally {db.close();}
});

test("live source preparation and lock settlement share the selected owner list",()=>{
 const source=ts.createSourceFile("driver.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 expect(source.parseDiagnostics).toHaveLength(0);
 for(const name of ["captureComponentRunSourceV1","buildComponentClosureV1","describeComponentsV1"]){
  const fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name);expect(fn).toBeDefined();
  const text=fn!.getText(source);expect(text).toContain("componentDescriptorCargoOwnersV1");expect(text).toContain("prepareComponentOwnersV1");expect(text).toContain("owners.map");
 }
 const capture=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="captureComponentRunSourceV1")!.getText(source);
 expect(capture.indexOf("authority.sourceRoot!==repoRoot")).toBeLessThan(capture.indexOf("componentDescriptorCargoOwnersV1"));
 expect(capture.indexOf("if(owned)")).toBeLessThan(capture.indexOf("componentDescriptorCargoOwnersV1"));
});
