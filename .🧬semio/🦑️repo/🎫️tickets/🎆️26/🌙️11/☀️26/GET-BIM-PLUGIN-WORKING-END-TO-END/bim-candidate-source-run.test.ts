import { expect,test } from "bun:test";
import { join,resolve } from "node:path";
import { Database } from "bun:sqlite";
import { describeBimLockReviewV1 } from "./bim-lock-review.ts";
import { runBimSourceHandoffV1 } from "./bim-candidate-source-run.ts";
import vectors from "./bim-candidate-source-run.vectors.json";

const digest=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
const content=(value:unknown)=>Buffer.from(JSON.stringify(value));
const plan="a".repeat(64),closure="b".repeat(64),sourceCut="c".repeat(64);
const root=resolve(import.meta.dirname,"🗑️generated"), reportPath=join(root,"report.json"), anchorPath=join(root,"source.json");
const basePath=join(root,"bim-candidate-source.json"),firstPath=join(root,"neutral.json"),finalPath=join(root,"next.json");
const anchor=content({schema:"semio.bim.frozen-lock-input/v1",stage:"am",output:"anw",planPin:plan,closure,sourceCut});
const stage=["d","e","f","1","2"].map(character=>character.repeat(64));

for(const row of vectors) test(row.name, async()=>{
  const delta={planPin:plan,closure,lockStagePins:[{id:"anw",sha256:"3".repeat(64)}],extra:"diagnostic" in row&&row.diagnostic?["Cargo.lock"]:[],omitted:[]};
  const description=describeBimLockReviewV1(delta);
  const review=content({...delta,...description,mode:"pre-landing",frozenSourceCut:sourceCut,base:[],lockDirectories:[join(root,"anw")]});
  const outputs=[basePath,firstPath,finalPath];
  if("mounted" in row&&row.mounted)outputs.push(join(root,"mounted.json"));
  if("history" in row&&row.history)outputs.push(join(root,"history.json"));
  if("tooling" in row&&row.tooling)outputs.push(join(root,"tooling.json"));
  const descriptors=outputs.slice(1).map(output=>content({changes:[output]}));
  const layers=descriptors.map((bytes,index)=>({review:join(root,index+".review.json"),reviewPin:digest(bytes),output:outputs[index+1]!}));
  const receipts=new Map<string,Uint8Array>([[anchorPath,anchor],[reportPath,review],...layers.map((layer,index)=>[layer.review,descriptors[index]!] as const)]);
  if("foreignReview" in row&&row.foreignReview)receipts.set(layers[0]!.review,content({changes:["foreign"]}));
  const create=(index:number)=>{
    const output=outputs[index]!;
    if(index===0){
      receipts.set(output,content({schema:"semio.bim.candidate-source/v1",sourceCut,closure,reportPin:digest(review),
        reviewPin:description.reviewPin,followups:stage,origin:join(root,"base-origin"),root:join(root,"base-held"),digest:"4".repeat(64)}));
      return;
    }
    const previous=receipts.get(outputs[index-1]!)!;
    const parent=JSON.parse(Buffer.from(previous).toString("utf8")), layerReceipt=(index+5).toString(16).repeat(64);
    receipts.set(output,content({...parent,origin:join(root,"layer-origin-"+index),root:join(root,"layer-held-"+index),digest:(index+7).toString(16).repeat(64),
      followups:[...parent.followups,layerReceipt],sourceLayer:{parentReceipt:index===1&&"wrongParent" in row&&row.wrongParent?"0".repeat(64):digest(previous),
        parentDigest:parent.digest,reviewReceipt:layers[index-1]!.reviewPin,receipt:layerReceipt,closure:"7".repeat(64)}}));
  };
  for(let index=0;index<row.resume;index++)create(index);
  if("orphan" in row&&row.orphan)receipts.delete(basePath);
  const calls:string[]=[];
  const result=runBimSourceHandoffV1({root,anchorPath,anchorPin:digest(anchor),reportPath,reportPin:digest(review),reviewPin:description.reviewPin,
    followups:stage,layers,signal:new AbortController().signal},{
      read:async path=>receipts.get(path),
      execute:async (script,args)=>{
        calls.push(script);
        if(script==="bim-candidate-assembly.ts"){expect(args).toEqual(["--capture",anchorPath,digest(anchor),digest(review),description.reviewPin,...stage.slice(2)]);create(0);}
        else {
          const index=outputs.indexOf(args[4]!);
          const parent=outputs[index-1]!;
          const {review,reviewPin,output}=layers[index-1]!;
          expect(args).toEqual([parent,digest(receipts.get(parent)!),review,reviewPin,output]);
          create(index);
        }
      },
  });
  if("error" in row) await expect(result).rejects.toThrow(row.error);
  else expect((await result).path).toBe(outputs.at(-1));
  using db=new Database(":memory:");
  const independent=db.query(`select case when key=0 then 'bim-candidate-assembly.ts' else 'bim-candidate-layer.ts' end as stage
    from json_each(?3) where key>=?1 and ?2=0 order by key`)
    .all(row.resume,"error" in row?1:0,JSON.stringify(outputs)) as {stage:string}[];
  expect(independent.map(item=>item.stage)).toEqual(row.expected);
  expect(calls).toEqual(row.expected);
});
