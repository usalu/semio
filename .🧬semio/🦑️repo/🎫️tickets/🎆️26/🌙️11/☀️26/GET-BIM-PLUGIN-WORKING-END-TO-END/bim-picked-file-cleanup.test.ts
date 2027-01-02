import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";
import cases from "./bim-picked-file-cleanup.vectors.json";
import { prepareBimPickedFileCleanupReleaseV1 } from "./bim-picked-file-cleanup-release-compose.ts";

const root=join(import.meta.dirname,"🗑️generated");
const beforePin="3b09f3f156955fbc0ce7e063e51eb908b1058de8a771d737b51128d2e1a7d157";
const before=await Bun.file(join(root,"sheet-objects",beforePin)).text();
expect(Bun.SHA256.hash(before,"hex")).toBe(beforePin);
const candidate=await prepareBimPickedFileCleanupReleaseV1();
const source=candidate.contents;
const begin=source.indexOf("export class PickedFileRefusedV1");
expect(begin).toBeGreaterThan(0);
const core=source.slice(begin).replaceAll(/^export /gm,"");
const transformed=new Bun.Transpiler({loader:"ts"}).transformSync(core);
const {openPickedFileV1}=new Function(transformed+"\nreturn {openPickedFileV1};")();
const routed={kind:"routed",artifactRef:"ifc"};
const error=(part:string)=>new Error("test "+part);

for(const row of cases) test(row.name, async()=>{
  const counts={released:0,opened:0,failed:0,finished:0,destroyed:0,cancelled:0},reports:string[]=[];
  let held=false;
  const controller=new AbortController();
  const task={signal:controller.signal,cancel:()=>controller.abort(),finish(){
    counts.finished++;
    if(row.at==="finish")throw error("finish");
  },progress(){}};
  let publish: (()=>void)|undefined;
  const port={
    select:async()=>({name:"Building.ifc"}),
    claim(){if(held)return false;held=true;return true;},
    release(){expect(held).toBe(true);held=false;counts.released++;},
    track(){if(row.at==="track")throw error("track");return task;},
    route:async()=>routed,
    resolveOwner:async()=>({id:"BIM"}),
    importInto:async()=>12,
    commit:(_owner:unknown,_instance:number,_task:unknown,adopt:()=>void)=>{
      publish=adopt;
      if(row.at==="cancel")return new Promise<boolean>(()=>{});
      if(row.at==="reject"||row.at==="destroy")return false;
      adopt();return true;
    },
    destroy(_owner:unknown, instance:number){
      expect(instance).toBe(12);
      counts.destroyed++;
      if(row.at==="destroy")throw error("destroy");
      return Promise.resolve();
    },
    report(message:string){reports.push(message);},
    notify(outcome:{kind:"opened"|"failed"|"cancelled"}){counts[outcome.kind]++;},
  };
  const flow=openPickedFileV1(port);
  if(row.at==="cancel"){
    for(let i=0;i<20&&!publish;i++)await Promise.resolve();
    expect(publish).toBeDefined();
    controller.abort(new DOMException("cancelled","AbortError"));
  }
  await expect(flow).resolves.toBeUndefined();
  expect(counts).toEqual(row.expected);
  expect(held).toBe(false);
  if(row.at==="track"){
    await openPickedFileV1({...port,track:()=>({...task,finish(){}})});
    expect(counts.released).toBe(2);
    expect(counts.opened).toBe(1);
  }
  if(row.at==="reject"||row.at==="cancel")expect(publish).toThrow();
  if(row.at==="finish"||row.at==="destroy")expect(reports.some(message=>message.includes(row.report))).toBe(true);
  using db=new Database(":memory:");
  expect(db.query("SELECT ?1 AS opened, ?2 + ?3 + ?4 AS notifications, NOT ?5 AS can_reopen").get(
    row.expected.opened,row.expected.opened,row.expected.failed,row.expected.cancelled,Number(held)
  )).toEqual({opened:row.expected.opened,notifications:1,can_reopen:1});
});

test("the selected release adds only the verified picked-file cleanup", async()=>{
  const parent=await Bun.file(join(root,"bim-outline-presentation-dc628bfecb2efcae2f23.json")).json();
  expect(candidate.review.changes.slice(0,153)).toEqual(parent.changes);
  expect(candidate.review.changes.length).toBe(154);
  expect(Bun.SHA256.hash(JSON.stringify(candidate.review)+"\n","hex")).toBe("b20bc1c4203971346b99a2dd8ccbd1100671b126dc302af3e03d758b5527d923");
});
