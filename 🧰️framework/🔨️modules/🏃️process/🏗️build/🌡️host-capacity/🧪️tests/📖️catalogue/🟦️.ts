/** 📖️ Contract: the message catalogue of the host capacity gate is complete. Every text the code names (a `formatHostCapacityV1` name, a `hostCapacityErrorV1` or `hostCapacityRefusalV1` refusal, a `messages.<name>` read) exists in English and German with the same placeholders, and the catalogue satisfies its own schema (checked by Ajv). A missing text used to surface as `undefined.replace` inside `fillHostCapacityV1` the first time a status, a wait report or a refusal needed it.
 * @see ../../🧬️schema/🔣️.json `Messages` and `Message`
 * @see ../../📏️decision/🟦️.ts `fillHostCapacityV1` */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {readdirSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {describeHostWaitReportV1,type HostWaitReportV1} from "../../📏️decision/⏳️eta/🟦️.ts";
import {formatHostCapacityErrorV1,type HostCapacityErrorV1} from "../../📏️decision/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";

const messages=schema.definitions.Messages.const as unknown as Readonly<Record<"en"|"de",Record<string,unknown>>>;
const roots=[resolve(import.meta.dir,"../.."),resolve(import.meta.dir,"../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity")];

const sources=(directory:string):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(entry=>{
 if(entry.name===".cache"||entry.name==="node_modules"||entry.name.startsWith("🧪")||entry.name==="🫀️liveness")return[];
 const path=join(directory,entry.name);
 return entry.isDirectory()?sources(path):entry.name.endsWith(".ts")&&!entry.name.endsWith(".test.ts")?[path]:[];
});
const texts=roots.flatMap(sources).map(path=>readFileSync(path,"utf8"));
const names=(pattern:RegExp):string[]=>[...new Set(texts.flatMap(text=>[...text.matchAll(pattern)].map(match=>match[1]!)))].sort();
const placeholders=(value:unknown):string[]=>typeof value==="string"?[...value.matchAll(/\{([A-Za-z]+)\}/gu)].map(match=>match[1]!).sort():[];
const leaves=(value:unknown,path:string):[string,unknown][]=>typeof value==="object"&&value!==null?Object.entries(value).flatMap(([key,child])=>leaves(child,path+"."+key)):[[path,value]];

test("both languages satisfy the Message schema (Ajv) and carry the same keys and placeholders",()=>{
 const check=new Ajv({strict:true,allowUnionTypes:true}).compile({definitions:schema.definitions,$ref:"#/definitions/Message"});
 for(const language of ["en","de"] as const)expect(check(messages[language]),`${language}: ${JSON.stringify(check.errors)}`).toBe(true);
 const english=new Map(leaves(messages.en,"")),german=new Map(leaves(messages.de,""));
 expect([...german.keys()].sort()).toEqual([...english.keys()].sort());
 for(const [path,value] of english)expect(placeholders(german.get(path)),path).toEqual(placeholders(value));
});

test("every text the code names exists in English and German",()=>{
 const formatted=names(/formatHostCapacityV1\(\s*[A-Za-z.()]+\s*,\s*"([A-Za-z]+)"/gu),read=names(/\bmessages\.([A-Za-z]+)/gu).filter(name=>name!=="en"&&name!=="de"),errors=names(/(?:hostCapacityErrorV1\(|formatHostCapacityErrorV1\([A-Za-z]+,|hostCapacityRefusalV1\([A-Za-z]+,)\s*"([A-Za-z]+)"/gu),union=texts.flatMap(text=>[...text.matchAll(/export function formatHostCapacityV1\([^)]*?name:([^,]+),values/gu)].flatMap(match=>match[1]!.split("|").map(name=>name.replace(/"/gu,"").trim())));
 expect(union.length).toBeGreaterThan(40);
 for(const language of ["en","de"] as const){
  for(const name of [...formatted,...read,...union])expect(name in messages[language],`${language} ${name}`).toBe(true);
  for(const name of errors)expect(name in (messages[language].errors as object),`${language} errors.${name}`).toBe(true);
 }
});

test("a wait report renders every estimate basis in both languages and a refusal renders every error name",()=>{
 const bases=Object.keys(messages.en.etaBases as object) as HostWaitReportV1["basis"][];
 for(const language of ["en","de"] as const){
  for(const basis of bases)for(const eta of [null,0,5000])for(const releasedBy of [undefined,{label:"build",pid:7,endsInMilliseconds:5000}]){
   const line=describeHostWaitReportV1(language,{id:"aaaaaaaa1",pid:7,operation:"run",waitedMilliseconds:3000,reason:"memory",needMegabytes:512,shortMegabytes:100,etaMilliseconds:eta,basis,...releasedBy===undefined?{}:{releasedBy},blockers:[{label:"cargo",state:"running",jobs:2,megabytes:900}]});
   expect(line,`${language} ${basis}`).not.toMatch(/undefined|\[object/u);expect(line.length).toBeGreaterThan(20);
  }
  for(const name of Object.keys(messages.en.errors as object) as HostCapacityErrorV1[])expect(formatHostCapacityErrorV1(language,name,{}),`${language} ${name}`).not.toMatch(/undefined/u);
 }
});
