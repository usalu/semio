/** 🏷️ Label references: every vector resolves to its label in both languages and terminologies (or is refused in English and German), the Python oracle walks the same rules independently, i18next resolves the selector-free references on the per-language catalogue to the same text, Ajv admits exactly the references the in-repo pattern admits, and renaming a label in its catalogue renames it for every reference in both languages without touching a journey. */
import Ajv2020 from "ajv/dist/2020.js";
import i18next from "i18next";
import {describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};
import {LabelRefusalV1,collectLabelReferencesV1,parseLabelReferenceV1,resolveLabelPairV1,resolveLabelV1,type LabelCataloguesV1,type LabelLanguageV1} from "../🟦️.ts";

type Source=Readonly<{perLanguage:boolean;tree?:unknown;en?:unknown;de?:unknown}>;
const catalogues=(sources:Readonly<Record<string,Source>>):LabelCataloguesV1=>Object.fromEntries(Object.entries(sources).map(([name,source])=>[name,(language:LabelLanguageV1)=>source.perLanguage?source[language]:source.tree]));
const here=dirname(fileURLToPath(import.meta.url)),languages=["en","de"] as const;

describe("label references",()=>{
 test("the Python oracle agrees with every vector",()=>{
  const oracle=spawnSync("python3",["-I",join(here,"🐍️.py")],{encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);
  expect(JSON.parse(oracle.stdout).failures).toEqual([]);
 });
 test("every vector resolves in both languages and terminologies or is refused bilingually",()=>{
  const all=catalogues(vectors.catalogues as never);
  for(const row of vectors.cases)for(const terminology of ["normal","beginner"] as const)for(const language of languages){
   const own=(row as unknown as Record<string,Record<string,string>|null|undefined>)[terminology],expected=(own===undefined?row.normal:own) as Record<string,string>|null;
   if(expected===null){
    let refusal:unknown;try{resolveLabelV1(all,row.reference,language,terminology);}catch(error){refusal=error;}
    expect(refusal,row.reference).toBeInstanceOf(LabelRefusalV1);
    expect((refusal as LabelRefusalV1).en).not.toBe((refusal as LabelRefusalV1).de);
   }else expect([row.reference,language,terminology,resolveLabelV1(all,row.reference,language,terminology)]).toEqual([row.reference,language,terminology,expected[language]]);
  }
 });
 test("i18next resolves the selector-free references on the per-language catalogue to the same text",async()=>{
  const ui=vectors.catalogues.ui,instance=i18next.createInstance();
  await instance.init({resources:{en:{translation:ui.en},de:{translation:ui.de}},lng:"en",returnObjects:false,interpolation:{escapeValue:false}});
  for(const row of vectors.cases.filter(row=>"i18next" in row))for(const language of languages)expect(instance.getFixedT(language)(`${(row as {i18next:string}).i18next}.normal`)).toBe(resolveLabelV1(catalogues(vectors.catalogues as never),row.reference,language));
 });
 test("Ajv admits exactly what the in-repo pattern admits",()=>{
  const ajv=new Ajv2020({strict:false}).compile(schema);
  for(const value of [...vectors.cases.map(row=>row.reference),...vectors.invalid]){
   const ours=(()=>{try{parseLabelReferenceV1(value);return true;}catch{return false;}})();
   expect([value,ajv(value)]).toEqual([value,ours]);
  }
  for(const value of vectors.invalid)expect(()=>parseLabelReferenceV1(value)).toThrow(LabelRefusalV1);
 });
 test("a rename in the catalogue reaches every reference in both languages",()=>{
  const sources=structuredClone(vectors.catalogues) as Record<string,Source>,rename=vectors.rename;
  const before=resolveLabelPairV1(catalogues(sources),rename.reference);
  let node=sources[rename.catalogue]!.tree as Record<string|number,unknown>;
  for(const key of rename.pointer.slice(0,-1))node=node[key] as Record<string|number,unknown>;
  node[rename.pointer.at(-1)!]=rename.to;
  expect(before).not.toEqual(rename.to);
  expect(resolveLabelPairV1(catalogues(sources),rename.reference)).toEqual(rename.to);
 });
 test("references are collected from journey documents by their keys only",()=>{
  expect(collectLabelReferencesV1({rows:[{target:{id:"a.b",role:"button",name:"ui:ui.common.cancel"},state:{text:"g3d:manifest.label"}}],url:"http:x",cancelLabel:"kinds:kinds[math.number].label"})).toEqual(["g3d:manifest.label","kinds:kinds[math.number].label","ui:ui.common.cancel"]);
 });
});
