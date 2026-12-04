import {test,expect} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {sha256} from "@noble/hashes/sha2.js";
import {bytesToHex} from "@noble/hashes/utils.js";
import Ajv from "ajv";
import fixture from "./🔗️alias.json" with {type:"json"};
import {cargoPreparationSourceRootV1} from "../../🟦️.ts";
import {assertCargoPreparationCutBytesV1,PreparationCutPathErrorV1} from "../🟦️.ts";

test("physical dependency refusal names the exact recipe, path and resolution stage",()=>{
 expect(new Ajv().validate({type:"object",required:["version","source","cases"],properties:{version:{const:1},source:{type:"string"},cases:{type:"array",items:{type:"object",required:["id","stage"],properties:{id:{enum:["source","selected"]},stage:{enum:["resolution-source","resolution-selected"]}},additionalProperties:false}}},additionalProperties:false},fixture)).toBe(true);
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});
 const hash=(s:string)=>bytesToHex(sha256(new TextEncoder().encode(s)));
 for(const item of fixture.cases){const box=mkdtempSync(join(base,"dep-")),live=join(box,"live"),cut=join(box,"cut"),source=join(live,"recipe.ts"),dependency=join(live,"node_modules","item.ts");try{
  mkdirSync(join(live,"node_modules"),{recursive:true});mkdirSync(cut);writeFileSync(source,"recipe");writeFileSync(join(cut,"recipe.ts"),"recipe");writeFileSync(dependency,fixture.source);
  const entry=(path:string,bytes:string)=>({path,kind:"file" as const,sha256:hash(bytes)}),row={version:1,root:live,sourceRoot:cargoPreparationSourceRootV1(),script:source,command:["run"],sources:[entry(source,"recipe"),entry(dependency,fixture.source)],resolverInputs:[],inputs:[],outputs:[],resolutions:[{source:item.id==="source"?dependency:source,specifier:"item",selected:item.id==="selected"?dependency:source}]};
  let failure:unknown;try{assertCargoPreparationCutBytesV1(live,cut,[row]);}catch(error){failure=error;}expect(failure).toBeInstanceOf(PreparationCutPathErrorV1);expect(failure).toMatchObject({path:dependency,recipe:source,stage:item.stage});expect(String(failure)).toContain(dependency);
 }finally{rmSync(box,{recursive:true,force:true});}}
});
