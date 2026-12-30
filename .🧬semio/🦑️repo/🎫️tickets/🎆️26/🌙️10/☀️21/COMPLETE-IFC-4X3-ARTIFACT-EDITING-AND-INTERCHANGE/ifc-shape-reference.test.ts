/** ⚖️ Compares repeated reference resolution across every native IFC schema. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import vectors from "./ifc-shape-reference-cases.json";
const require=createRequire(import.meta.url),Ajv=require("ajv/dist/2020").default;
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema");
const kinds={snapshot:"🔣️.json",mutation:"🧬️mutations/🔣️.json",diff:"🔺️diff/🔣️.json",application:"🏷️templates/✍️apply/🔣️.json"};
const ajv=new Ajv({strict:false,validateFormats:false}),validators=new Map();
ajv.addMetaSchema(require("ajv/dist/refs/json-schema-draft-07.json"));
for(const [kind,path] of Object.entries(kinds)){
  const schema=await Bun.file(resolve(root,path)).json();
  ajv.addSchema(schema);
  validators.set(kind,schema.$id);
}
const modules=await Promise.all(["baseline","candidate"].map(name=>import(pathToFileURL(resolve(import.meta.dirname,"🗑️generated","shape-reference-"+name+".mjs")).href)));
function native(value:unknown):unknown {
  if(Array.isArray(value))return value.map(native);
  if(!value||typeof value!=="object")return value;
  const object=value as Record<string,unknown>;
  return Object.fromEntries(Object.entries(object).map(([key,item])=>{
    const decimal=key==="id"||key==="target"||key==="bits"||key==="value"&&(object.kind==="integer"||object.kind==="reference");
    return [key,decimal&&typeof item==="string"&&/^-?\d+$/u.test(item)?BigInt(item):native(item)];
  }));
}
function evaluate(owner:any,kind:string,source:unknown,cancelAt?:number){
  const progress:unknown[]=[],controller=new AbortController();
  const options={signal:controller.signal,onProgress:(event:unknown)=>{
    progress.push(event);
    if(progress.length===cancelAt)controller.abort("schema walk cancelled");
  }};
  try{
    owner.runIfcEdit(owner.validateIfcNativeShapeSteps(native(source),kind,options),options);
    return {valid:true,progress};
  }catch(error){
    return {valid:false,error:String(error),progress};
  }
}
for(const [i,vector] of vectors.entries()){
  test(vector.kind+" reference path "+i+" agrees with Ajv and original native trace",()=>{
    expect(ajv.getSchema(validators.get(vector.kind))(vector.input)).toBe(vector.valid);
    const baseline=evaluate(modules[0],vector.kind,vector.input);
    expect(baseline.valid).toBe(vector.valid);
    expect(evaluate(modules[1],vector.kind,vector.input)).toEqual(baseline);
  });
}
test("a repeated path retains cancellation and complete progress prefix",()=>{
  const base=evaluate(modules[0],"mutation",vectors[4]!.input,10);
  expect(base.valid).toBe(false);
  expect(base.progress).toHaveLength(10);
  expect(evaluate(modules[1],"mutation",vectors[4]!.input,10)).toEqual(base);
});
