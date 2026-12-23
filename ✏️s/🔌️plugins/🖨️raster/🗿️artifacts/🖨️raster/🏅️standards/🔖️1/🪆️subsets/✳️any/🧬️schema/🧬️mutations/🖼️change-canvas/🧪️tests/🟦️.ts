/** 🖼️ Canvas, guide and clipping vectors: Ajv judges every payload against its leaf schema, and an independent application of it reproduces the committed after-document. */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {semioSchemaAjvV1} from "@semio-tech/framework/schema/oracles/validator";
import canvasSchema from "../🧬️schema/🔣️.json";
import guidesSchema from "../../📏️change-guides/🧬️schema/🔣️.json";
import clippingSchema from "../../✂️change-layer-clipping/🧬️schema/🔣️.json";

const root=join(import.meta.dir,"../../../../🧪️tests/🧫️fixtures/🧬️mutations");
const ajv=semioSchemaAjvV1({allErrors:true});
const read=(directory:string,file:string)=>JSON.parse(readFileSync(join(root,directory,file,"🔣️.json"),"utf8"));

const vectors=[
  {directory:"🖼️change-canvas/🖼️resizes",schema:canvasSchema,apply:(document:any,m:any)=>{expect(document.canvas).toEqual(m.expected);document.canvas=m.canvas;}},
  {directory:"📏️change-guides/📏️replaces",schema:guidesSchema,apply:(document:any,m:any)=>{expect(document.guides??[]).toEqual(m.expected);document.guides=m.guides;}},
  {directory:"✂️change-layer-clipping/✂️clips",schema:clippingSchema,apply:(document:any,m:any)=>{document.layers.find((layer:any)=>layer.id===m.layerId).clipping=m.clipping;}},
];

for(const {directory,schema,apply} of vectors){
  test(`${directory} is accepted by its schema and reaches the committed after-document`,()=>{
    const mutation=read(directory,"🦠️mutation");
    const validate=ajv.compile(schema);
    expect(validate(mutation),JSON.stringify(validate.errors)).toBe(true);
    expect(validate({...mutation,extra:1})).toBe(false);
    const document=read(directory,"📸️snapshot/⬅️before");
    apply(document,mutation);
    expect(document).toEqual(read(directory,"📸️snapshot/➡️after"));
  });
}

test("the leaf schemas refuse what no compositor can cover",()=>{
  const canvas=ajv.getSchema(canvasSchema.$id)??ajv.compile(canvasSchema);
  const guides=ajv.getSchema(guidesSchema.$id)??ajv.compile(guidesSchema);
  const rectangle={x:0,y:0,width:1,height:1};
  expect(canvas({mutation:"changeCanvas",expected:rectangle,canvas:{...rectangle,width:0}})).toBe(false);
  expect(canvas({mutation:"changeCanvas",expected:rectangle,canvas:{...rectangle,width:16385}})).toBe(false);
  expect(guides({mutation:"changeGuides",expected:[],guides:[{axis:"diagonal",position:0}]})).toBe(false);
});
