import { expect,test } from "bun:test";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join,resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv/dist/2020";
import { JSDOM } from "jsdom";
import cases from "./ifc-chosen-language-cases.json";
import schema from "./ifc-chosen-language.schema.json";

const proto = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const input = resolve(process.env.IFC_TEST_LANGUAGE_LOADER ?? join(proto,"loader.ts"));
const destination = join(import.meta.dirname,"🗑️generated","ifc-chosen-language-test");
await mkdir(destination,{recursive:true});
const actual = await readFile(input,"utf8");
const fixture = actual.replace('declare const IFC_APP_VERSION: string;', 'const IFC_APP_VERSION = "test";');
const code = 'export function activateIfcEditor(){globalThis.ifcAcceptanceActivate();}';
await writeFile(join(destination,"app.js"),code);
const html = await readFile(join(proto,"index.html"),"utf8");

test("Chosen-language neutral vectors are valid",()=>expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true));
for(const [index,row] of cases.entries())test(row.case,async()=>{
 const dom = new JSDOM(html,{url:"https://ifc.invalid/"});
 const { document, localStorage } = dom.window;
 const language = document.getElementById("language") as HTMLSelectElement;
 const key = "ifc.editor.language";
 const state = { launches:0 };
 const substitutions = {
  document,
  localStorage: row.case==="storage-unavailable" ? undefined : localStorage,
  ifcAcceptanceActivate: ()=>{state.launches++;},
 };
 const saved = new Map(Object.keys(substitutions).map(k=>[k,Object.getOwnPropertyDescriptor(globalThis,k)]));
 if(row.saved!==null) localStorage.setItem(key,row.saved);
 const pause = async()=>{for(let turn=0;turn<6;turn++)await new Promise(r=>setTimeout(r,0));};
 try{
  for(const [k,value] of Object.entries(substitutions))Object.defineProperty(globalThis,k,{configurable:true,value});
  const entry = join(destination,"loader-"+index+".ts");
  await writeFile(entry,fixture);
  await import(pathToFileURL(entry).href);
  await pause();
  if(row.choose!==null){language.value=row.choose;language.dispatchEvent(new dom.window.Event("change"));await pause();}
  expect(language.value).toBe(row.state);
  expect(localStorage.getItem(key)).toBe(row.expected);
  expect(state.launches).toBe(row.launches);
  if (!row.state) expect(document.documentElement.lang).toBe("mul");
 }finally{
  for(const [k,value] of saved) if(value)Object.defineProperty(globalThis,k,value);else Reflect.deleteProperty(globalThis,k);
  dom.window.close();
 }
});
