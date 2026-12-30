import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {createHash} from "node:crypto";

const root=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened"),port=resolve(root,"🟦️.ts"),owner=resolve(root,"🔒️adapter/🟦️.ts"),policy=resolve(root,"🧬️schema/📏️policy.json");
const hash=(value:string)=>createHash("sha256").update(value).digest("hex"),one=(value:string,old:string,next:string)=>{if(value.split(old).length!==2)throw Error("field overlay anchor changed");return value.replace(old,next);};
const source=new Map([port,owner,policy].map(path=>[path,readFileSync(path,"utf8")]));
for(const [path,pin] of [[port,"30372b24fdf4a8e9b5d715c96f65b10a31d56dfa54251bc130d03dcf2e069e3a"],[owner,"ec349fd48c15b34c8b6fa7846622d6d439d0e18e626278d95238947ed2213400"],[policy,"dcfc59ea20953d51c5b9634c97cbb55078618ec5a2783310c5e16e8f4f1b0fd3"]])if(hash(source.get(path)!)!==pin)throw Error("field owner preimage changed");
let p=source.get(port)!;
p=one(p,'  press(selector: string, key: string): Promise<void>;','  press(selector: string, key: string): Promise<void>;\n  fill(selector: string, value: string): Promise<void>;\n  readValue(selector: string): Promise<string>;');
let o=source.get(owner)!;
o=one(o,'    async press(selector, key) { check(); await (await one(selector)).press(key, { timeout: policy.selectorTimeoutMs }); check(); },','    async press(selector, key) { check(); await (await one(selector)).press(key, { timeout: policy.selectorTimeoutMs }); check(); },\n    async fill(selector, value) { check(); if (typeof value !== "string" || value.length > policy.maxValueChars) throw Error("Field value exceeds its bound"); await (await one(selector)).fill(value, { timeout: policy.selectorTimeoutMs }); check(); },\n    async readValue(selector) { check(); const value = await (await one(selector)).inputValue({ timeout: policy.selectorTimeoutMs }); check(); if (value.length > policy.maxValueChars) throw Error("Field value exceeds its bound"); return value; },');
o=one(o,'    press: (selector, key) => track(() => operations.press(selector, key)),','    press: (selector, key) => track(() => operations.press(selector, key)),\n    fill: (selector, value) => track(() => operations.fill(selector, value)),\n    readValue: selector => track(() => operations.readValue(selector)),');
export const updates=new Map([[port,p],[owner,o]]);
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:hash(source.get(file)!),after:hash(text),bytes:Buffer.byteLength(text)}));
export function register(){Bun.plugin({name:"ifc-opened-field-overlay",setup(build){build.onLoad({filter:/.*/},({path})=>{const contents=updates.get(path);if(contents!==undefined)return {contents,loader:"ts",resolveDir:dirname(path)};});}});}
if(import.meta.main)console.log(JSON.stringify({version:1,policy:hash(source.get(policy)!),plan},null,2));
