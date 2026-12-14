import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {captureRetainedSingletonEvidenceV1,assertRetainedSingletonEvidenceV1} from "../🟦️.ts";

test("scoped compiler evidence binds exact cut, receipt, packet bytes and selected identity",()=>{
 const row={pluginId:"stdio",packageId:"semio:stdio",version:"1",component:{sha256:"b".repeat(64)},descriptor:{sha256:"c".repeat(64)},receipt:{schema:"fixture",value:1}};
 const evidence=captureRetainedSingletonEvidenceV1(fixture.sourceCutDigest,[{row,componentCompiler:{kind:"component",sha256:row.component.sha256},descriptorEmitter:{kind:"emitter",sha256:row.descriptor.sha256}}]);
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");
 for(const c of fixture.cases){
  const value=structuredClone(evidence),target=structuredClone(row);
  if(c.mutate==="cut")value.sourceCutDigest="0".repeat(64);
  if(c.mutate==="receipt")target.receipt.value++;
  if(c.mutate==="compiler")value.packages[0]!.componentCompiler.canonical+=" ";
  if(c.mutate==="emitter")value.packages[0]!.descriptorEmitter.canonical+=" ";
  if(c.mutate==="component")target.component.sha256="0".repeat(64);
  if(c.mutate==="descriptor")target.descriptor.sha256="0".repeat(64);
  if(c.mutate==="digest")value.packages[0]!.componentCompiler.sha256="0".repeat(64);
  if(c.mutate==="package")target.packageId="semio:foreign";
  if(c.mutate==="duplicate")value.packages.push(structuredClone(value.packages[0]!));
  if(c.mutate==="missing")value.packages.pop();
  expect(validate(value)).toBe(c.mutate!=="missing");
  let actual=true;try{assertRetainedSingletonEvidenceV1(value,fixture.sourceCutDigest,[target]);}catch{actual=false;}
  const actualRow=value.packages[0],baseline=evidence.packages[0]!;
  const oracle=Object.values(db.query("select ? = ? and ? = ? and ? = ? and ? = 1 and ? = ? and ? = ? and ? = ? and ? = ? and ? = ?").get(value.sourceCutDigest,fixture.sourceCutDigest,actualRow?.packageId??"",target.packageId,actualRow?.receipt.canonical??"",JSON.stringify(target.receipt,Object.keys(target.receipt).sort()),value.packages.length,actualRow?.componentCompiler.canonical??"",baseline.componentCompiler.canonical,actualRow?.descriptorEmitter.canonical??"",baseline.descriptorEmitter.canonical,actualRow?.componentSha256??"",target.component.sha256,actualRow?.descriptorSha256??"",target.descriptor.sha256,actualRow?.componentCompiler.sha256??"",baseline.componentCompiler.sha256)!)[0]===1;
  expect(actual).toBe(c.accepted);
  expect(oracle).toBe(c.accepted);
 }
 db.close();
});
