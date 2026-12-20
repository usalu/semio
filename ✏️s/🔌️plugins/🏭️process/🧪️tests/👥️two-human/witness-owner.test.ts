import {expect,test} from "bun:test";
import Ajv from "ajv";
import inspectionCases from "./🏷️inspection-text.json";
import {readProcessSteps} from "./🟦️.ts";

test("first-party Process witnesses expose the complete journey owners",async()=>{
 const edit=await import("./process-two-peer-edit.ts"),cross=await import("./process-two-peer-cross-undo.ts"),journeys=await import("./process-two-peer-journeys.ts"),law=await import("./process-two-peer-law.ts");
 expect(typeof edit.createEditWitness).toBe("function");expect(typeof cross.createEditWitness).toBe("function");expect(typeof journeys.createReconnectWitness).toBe("function");expect(typeof journeys.createEditWitness).toBe("function");expect(typeof law.splitBaselineV1).toBe("function");
});

test("the Process witness reads complete typed timelines in both locales",async()=>{
 const schema={type:"array",items:{type:"object",required:["locale","text","expect"],properties:{locale:{enum:["en","de"]},text:{type:"string"},expect:{anyOf:[{type:"null"},{type:"object",required:["id","kind"],properties:{id:{type:"string",pattern:"^step-[a-z0-9-]+$"},kind:{enum:["Cut","Drill","Attach"]}}}]}}}};
 expect(new Ajv().validate(schema,inspectionCases)).toBe(true);
 const signal=new AbortController().signal;
 for(const locale of ["en","de"] as const){
  const valid=inspectionCases.filter(row=>row.locale===locale&&row.expect!==null);
  const read=(rows:readonly {text:string}[])=>{
   let index=0;
   return readProcessSteps({
    click:async selector=>{const row=/data-tree-window-row="(\d+)"/u.exec(selector);if(row)index=Number(row[1]);},
    observe:async selector=>selector.includes("document.steps")?[{visible:true,text:"",attributes:{"data-tree-window-total":String(rows.length),"data-tree-window-offset":"0","data-tree-window-length":String(rows.length)}}]:[{visible:true,text:rows[index]!.text,attributes:{}}],
   },signal,locale);
  };
  expect(await read(valid)).toEqual(valid.map((row,index)=>({index,...row.expect})));
  for(const row of inspectionCases.filter(row=>row.locale===locale&&row.expect===null))await expect(read([row])).rejects.toThrow("typed step id and kind");
 }
});
