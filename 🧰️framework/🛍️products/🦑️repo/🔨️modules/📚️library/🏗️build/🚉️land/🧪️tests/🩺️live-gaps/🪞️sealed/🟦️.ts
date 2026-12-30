/** 🪞️ Law: `repo land` runs from a sealed image whose loader answers `readFileSync` of a file of the image with the captured bytes, so the checks of the live tree read imports, manifests and the tool view live.
 * @see ../../../🩺️live-gaps/🟦️.ts @see ../../🪞️sealed-read/🟦️.ts */
import {expect,mock,test} from "bun:test";
import * as fs from "node:fs";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";

const real={...fs},originalRead=fs.readFileSync,captured=new Map<string,string>();
mock.module("node:fs",()=>({...real,default:{...real},readFileSync:(name:unknown,options?:BufferEncoding|{encoding?:BufferEncoding})=>{
 const bytes=captured.get(resolve(String(name)));
 if(bytes===undefined)return originalRead(name as string,options as BufferEncoding);
 return options===undefined?Buffer.from(bytes):Buffer.from(bytes).toString(typeof options==="string"?options:options.encoding);
}}));
const gaps=await import("../../../🩺️live-gaps/🟦️.ts");
const {landToolViewV1}=await import("../../../🔬️gates/🧰️tool-check/🟦️.ts");
const {landNativeViewV1}=await import("../../../🧬️native/🟦️.ts");

test("the imports, the manifests and the tool view of the live tree are read live, not from the image",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-live-gaps-sealed-"));
 const put=(file:string,live:string,image:string)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),live);captured.set(join(root,file),image);};
 try{
  put("lib/a.ts",'import "./gone.ts";\n',"export {};\n");
  put("Cargo.toml",'[workspace]\nmembers=["absent"]\n','[workspace]\nmembers=[]\n');
  expect(fs.readFileSync(join(root,"lib/a.ts"),"utf8")).toBe("export {};\n");
  const rules={roots:["lib"],extensions:[".ts"],skipped:[],changedWithinHours:4,named:3,beside:{roots:["lib"],skipped:[],indexFile:"index.json"}};
  expect((await gaps.landImportGapsV1({root,changeset:{entries:[],bytes:new Map()},rules,cache:join(root,"cache")})).blocking.map(gap=>gap.target)).toEqual(["lib/gone.ts"]);
  expect((await gaps.landManifestGapsV1(root,async()=>[],{roots:["Cargo.toml"]})).map(gap=>gap.target)).toEqual(["absent/Cargo.toml"]);
  expect(new TextDecoder().decode(landToolViewV1(root,join(root,"overlay"),{entries:[]}).read("lib/a.ts"))).toBe('import "./gone.ts";\n');
  expect(landNativeViewV1(root,[],new Map())("lib/a.ts")).toBe('import "./gone.ts";\n');
 }finally{captured.clear();rmSync(root,{recursive:true,force:true});}
});
