/** 🪞️ Law: under the sealed image of the running tool, whose loader answers `readFileSync` of a file of the image with the captured bytes, the view of the tool check still reads the live tree and the stage folders live.
 * @see ../../🔌️builder/🟦️.ts `toolViewV1` */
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
const {toolViewV1}=await import("../../🔌️builder/🟦️.ts");

test("the live view and a stage view read what is on disk, not what the image captured",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-tool-sealed-"));
 const put=(file:string,live:string,image:string)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),live);captured.set(join(root,file),image);};
 try{
  put("lib/a.ts","live","captured");put("stage/tree/lib/b.ts","staged","captured");put("stage/stage.json",'{"deletes":["lib/gone.ts"]}','{"deletes":[]}');put("lib/gone.ts","gone","gone");
  const text=(bytes:Uint8Array|undefined)=>bytes===undefined?undefined:new TextDecoder().decode(bytes);
  expect(fs.readFileSync(join(root,"lib/a.ts"),"utf8")).toBe("captured");
  expect(text(toolViewV1(root).read("lib/a.ts"))).toBe("live");
  const staged=toolViewV1(root,join(root,"stage"));
  expect([text(staged.read("lib/b.ts")),text(staged.read("lib/gone.ts")),text(staged.read("lib/a.ts")),text(staged.read("lib/none.ts"))]).toEqual(["staged",undefined,"live",undefined]);
 }finally{captured.clear();rmSync(root,{recursive:true,force:true});}
});
