import {test,expect} from "bun:test";
import Ajv from "ajv";
import {readFile} from "node:fs/promises";
import {fileDropPortV1,droppedFileImportEffectV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
test("photo drop selects payload action and retains set limits",async()=>{
 const f=JSON.parse(await readFile(new URL("./🧫️photo-drop-route.json",import.meta.url),"utf8"));
 expect(new Ajv().validate({type:"object",required:["action","accept","fileMax","setMax","file"],properties:{action:{type:"string"},accept:{type:"array",items:{type:"string"},minItems:1},fileMax:{type:"integer",minimum:1},setMax:{type:"integer",minimum:1},file:{type:"object",required:["name","type"]}}},f)).toBe(true);
 const app={commands:[{id:f.action,args:[{id:"fileDrop",schema:{options:f.accept.map((value:string)=>({value}))}},{id:"fileDropBytes",schema:{max:f.fileMax}},{id:"fileDropSet",schema:{max:f.setMax}}]}]};
 const port=fileDropPortV1(app as never,f.file);
 expect(port?.action).toBe(f.action);expect(port?.maximumSetBytes).toBe(f.setMax);
 const file=new File([new Uint8Array([0,255,42])],f.file.name,{type:f.file.type});
 expect(JSON.stringify(droppedFileImportEffectV1(port!,[file]))).toContain(f.action);
});
