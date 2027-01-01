import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { bimEvidenceCheckpointPathsV1,runBimCandidateEvidenceV1 } from "./bim-candidate-evidence.ts";
import vectors from "./bim-candidate-evidence.vectors.json";

const root=join(import.meta.dirname,"🗑️generated"),buildPin="a".repeat(64),candidatePin="b".repeat(64),suitePin="c".repeat(64),baselinePin="d".repeat(64);
const input={root,buildPin,candidatePin,suitePin,baselinePin,signal:new AbortController().signal};
const names=["browser","speed","upgrade"] as const;
type Phase=typeof names[number];
const paths=bimEvidenceCheckpointPathsV1(input);
const encode=(value:unknown)=>Buffer.from(JSON.stringify(value));
const sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");

test("a Pages rebind keeps browser and speed proofs and reruns the baseline-bound upgrade",()=>{
  const rebound=bimEvidenceCheckpointPathsV1({...input,baselinePin:"e".repeat(64)});
  expect(rebound.browser).toBe(paths.browser);
  expect(rebound.speed).toBe(paths.speed);
  expect(rebound.upgrade).not.toBe(paths.upgrade);
});
for(const row of vectors)test("BIM release evidence "+row.name,async()=>{
  using database=new Database(":memory:");
  const oracle=database.query(`with stages(phase,i) as (values ('browser',0),('speed',1),('upgrade',2)),
    done as (select value phase from json_each(?1)),
    remaining as (select * from stages where phase not in (select phase from done) order by i)
    select case when (?2 is not null or exists(select 1 from stages later join done on done.phase=later.phase
      join remaining earlier on earlier.i<later.i)) then '[]' else
      (select json_group_array(phase) from remaining where (?3 is null or i<=(select i from stages where phase=?3))
        and (?4 is null or i<=(select i from stages where phase=?4))) end as tasks`)
    .get(JSON.stringify(row.retained),"changed" in row?row.changed:null,"fail" in row?row.fail:null,"foreign" in row?row.foreign:null) as {tasks:string};
  expect(JSON.parse(oracle.tasks)).toEqual(row.tasks);
  const receipts=new Map<string,Uint8Array>(),recorded=new Map<string,Uint8Array>();
  const callOrder:string[]=[],checks:string[]=[];
  const producedPath=(phase:Phase)=>join(root,"generated-"+phase,"pages-"+phase+"-proof.json");
  const produce=(phase:Phase)=>{
    const path=producedPath(phase),bytes=encode({phase});
    receipts.set(path,bytes);
    return {path,pin:sha(bytes)};
  };
  for(const phase of names)if(row.retained.includes(phase)){
    const evidence=produce(phase);
    recorded.set(paths[phase],encode({...evidence,phase,buildPin,candidatePin,suitePin,...(phase==="upgrade"?{baselinePin:"changed" in row&&row.changed==="baseline"?"e".repeat(64):baselinePin}:{})}));
    if("changed" in row&&row.changed==="marker"&&phase==="browser")recorded.set(paths[phase],encode(null));
    if("changed" in row&&row.changed===phase)receipts.set(evidence.path,encode({phase:"changed"}));
  }
  const task=runBimCandidateEvidenceV1(input,{
    read:async path=>recorded.get(path)??receipts.get(path),
    publish:async(path,receipt)=>{expect(recorded.has(path)).toBe(false);recorded.set(path,encode(receipt));},
    produce:async(phase,browser)=>{
      callOrder.push(phase);
      expect(browser).toEqual(phase==="browser"?undefined:{path:producedPath("browser"),pin:sha(encode({phase:"browser"}))});
      if("fail" in row&&row.fail===phase)throw Error("fixture failed");
      if("foreign" in row&&row.foreign===phase)return "/foreign/acceptance/pages-browser-proof.json";
      return produce(phase).path;
    },
    verify:async(phase,source,bytes)=>{
      checks.push(phase);
      expect(sha(bytes)).toBe(source.pin);
      expect(JSON.parse(bytes.toString()).phase).toBe(phase);
      if(phase==="browser")return {checks:[{result:"pending"}]};
    },
  });
  if(row.valid){
    const summary=await task;
    expect(summary.visual).toEqual({checks:[{result:"pending"}]});
    expect(checks).toEqual(names);
    expect(summary.upgrade.path).toBe(producedPath("upgrade"));
  }else await expect(task).rejects.toThrow();
  expect(callOrder).toEqual(row.tasks);
});

test("evidence command requires explicit recognized combined intent",async()=>{
 const {parseBimCandidateEvidenceArgumentsV1}=await import("./bim-candidate-evidence.ts");
 expect(parseBimCandidateEvidenceArgumentsV1([buildPin])).toEqual({sourcePin:buildPin});
 expect(parseBimCandidateEvidenceArgumentsV1([buildPin,"--source-intent","lturn-route-schedule"])).toEqual({sourcePin:buildPin,sourceIntent:"lturn-route-schedule"});
 expect(()=>parseBimCandidateEvidenceArgumentsV1([buildPin,"--source-intent","other"])).toThrow();
 expect(()=>parseBimCandidateEvidenceArgumentsV1([buildPin,"--source-intent"])).toThrow();
});
