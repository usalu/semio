/** ⏱️ Exercises actual operation status updates against a controlled clock and JSDOM live region. */
import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv/dist/2020.js";
import { JSDOM } from "jsdom";
import cases from "./ifc-progress-pacing-cases.json";
import schema from "./ifc-progress-pacing.schema.json";

const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts";
let source=readFileSync(path,"utf8");
if(process.env.IFC_PROGRESS_PACING_OVERLAY==="1") source=(await import("./ifc-progress-pacing-overlay.ts")).paceProgressSource(source);
const start=source.indexOf("async function operate("),end=source.indexOf("\nasync function frameModel(",start);
if(start<0||end<0) throw new Error("Missing editor operation handler");
const operation=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end));
const create=new Function("ui",`
let locale="en",operation;
const performance={now:()=>ui.now};
const setStatus=(key,details)=>ui.write(key+(details?" · "+details:""));
const modelStatus=()=>ui.write("ready");
const updateControls=()=>{};
`+operation+`return {operate,cancel:()=>operation?.controller.abort()};`);

test("neutral progress vectors match their schema",()=>expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true));
for(const row of cases) test(row.id,async()=>{
  const dom=new JSDOM('<div role="status"></div>');
  const region=dom.window.document.querySelector('[role="status"]')!;
  const writes:string[]=[];
  const ui={now:0,write:(message:string)=>{region.textContent=message;writes.push(region.textContent);}};
  const handler=create(ui);
  try {
    await handler.operate(row.kind,({progress,signal}:{progress:(event:{phase:string;completed:number;total:number})=>void;signal:AbortSignal})=>{
      for(const [index,[now,phase,completed,total]] of row.events.entries()){
        ui.now=Number(now);
        if(row.cancel&&index===1) handler.cancel();
        progress({phase:String(phase),completed:Number(completed),total:Number(total)});
      }
      signal.throwIfAborted();
    });
    expect(writes).toEqual(row.expected);
    expect(region.textContent).toBe(row.expected.at(-1));
  } finally {dom.window.close();}
});
