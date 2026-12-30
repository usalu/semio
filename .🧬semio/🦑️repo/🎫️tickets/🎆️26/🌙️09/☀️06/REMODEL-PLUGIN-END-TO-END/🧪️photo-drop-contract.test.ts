import {describe,it,expect} from "vitest";
import Ajv2020 from "ajv/dist/2020";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🛬️file-drop-payload.json";
import {fileDropPortV1,droppedFileImportEffectV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";

describe("drop launcher and window payload",()=>{
 it("has valid independent neutral vectors",()=>{
  const schema={type:"object",required:["launcher","payload","file","cases"],properties:{launcher:{type:"string",minLength:1},payload:{type:"string",minLength:1},file:{type:"object",required:["name","type"],properties:{name:{type:"string"},type:{type:"string"}}},cases:{type:"array",minItems:1,items:{type:"object",required:["id","alias","action","command","picked","accept"],properties:{id:{type:"string"},alias:{type:["string","number","null"]},action:{type:"boolean"},command:{type:"boolean"},picked:{type:"boolean"},accept:{type:"boolean"}}}}}};
  expect(new Ajv2020().validate(schema,fixture)).toBe(true);
 });
 for(const row of fixture.cases)it(row.id,()=>{
  const args:any[]=[{id:"fileDrop",schema:{options:[{value:"image/png"}]}},{id:"fileDropBytes",schema:{max:1024}},{id:"fileDropSet",schema:{max:4096}}];
  if(row.alias!==null)args.push({id:"fileDropPayloadAction",schema:{kind:"schema" in row ? row.schema : "string"},default:row.alias});
  if(row.picked)args.push({id:"fileDropPick",schema:{kind:"boolean"}});
  const app:any={commands:[{id:fixture.launcher,args},...(row.command?[{id:fixture.payload,args:[]}]:[])],modes:[],actions:row.action?[{id:fixture.payload}]:[],windowKinds:"windowKind" in row && row.windowKind ? [{actions:[{id:fixture.payload}]}] : []};
  const port=fileDropPortV1(app,fixture.file);expect(Boolean(port)).toBe(row.accept);
  if(port){expect(port.action).toBe(fixture.launcher);const effect:any=droppedFileImportEffectV1(port,[new File(["x"],fixture.file.name,{type:fixture.file.type})]);expect(effect.requestFileOpen.importAction).toBe(row.alias??fixture.launcher)}
 });
});
