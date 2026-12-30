/** 🧾 Checks the native blank-to-wall contract against an independent IFC reader. */
import { expect,test } from "bun:test";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const fixture=await Bun.file(resolve(root,"✏️editor/tests.json")).json();
const {blankWallSeed:seed,globalIds}=fixture;

test("blank, inserted point and retyped wall preserve the intended IFC source contract",async()=>{
  const text=await Bun.file(resolve(root,"✏️editor/blank.ifc")).text();
  const data=/DATA;\s*ENDSEC;/;
  expect(data.test(text)).toBe(true);
  expect(seed.insert).toBe("/entities/-");
  expect(seed.retype).toBe("/entities/0");
  const guid=globalIds[1].compressed;
  const id=371;
  const append=(line:string)=>text.replace(data,()=>"DATA;\n"+line+"\nENDSEC;");
  const point=append("#"+id+"="+seed.templateType+"((0.,0.,0.));");
  const wall=append("#"+id+"="+seed.wallType+"('"+guid+"',$,$,$,$,$,$,$,$);");
  const web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),api=new web.IfcAPI();
  await api.Init();
  const buffers=[text,point,wall].map(source=>api.OpenModel(new TextEncoder().encode(source)));
  try {
    expect(api.GetLineIDsWithType(buffers[0],web[seed.templateType]).size()).toBe(0);
    expect(api.GetLineIDsWithType(buffers[0],web[seed.wallType]).size()).toBe(0);
    expect(api.GetLineIDsWithType(buffers[1],web[seed.templateType]).get(0)).toBe(id);
    expect(api.GetLineIDsWithType(buffers[2],web[seed.wallType]).get(0)).toBe(id);
    const saved=api.GetLine(buffers[2],id).GlobalId.value;
    expect(saved).toBe(guid);
    expect(saved.length).toBe(seed.guidLength);
    expect([...saved].every(char=>seed.guidAlphabet.includes(char))).toBe(true);
  } finally {for(const model of buffers)api.CloseModel(model);}
});
