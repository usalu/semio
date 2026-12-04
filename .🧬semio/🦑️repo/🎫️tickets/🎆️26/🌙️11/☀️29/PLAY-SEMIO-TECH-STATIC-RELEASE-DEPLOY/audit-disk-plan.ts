/** 📐️ Replays the captured Play component disk plan without launching a build. */
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
const workspace="/Users/ueli/.l/3f08/sp/p",live=process.cwd();
const capture=join(live,".cache","s","9a903b520ff9"),graphs=process.argv[2]!;
const native="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build";
const driver=join(native,"🧩️component-pass"),play="🏢️semio-tech/🎡️play";
const [recipe,components,planner,admission,gate]=await Promise.all([
 import(join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts")),
 import(join(workspace,play,"🔨️modules/🧩️runtime/🟦️.ts")),
 import(join(live,driver,"🟦️.ts")),
 import(join(live,native,"🎟️admission/🟦️.ts")),
 import(join(live,driver,"💾️storage-gate/🟦️.ts")),
]);
const project=JSON.parse(readFileSync(join(workspace,play,"📋️project.json"),"utf8"));
const {plan}=recipe.nativeBuildPipelinePlanV1(workspace,project.targets.build.metadata.semio.release,"release",new Set(components.playRuntimeComponentIds()));
const schema=JSON.parse(readFileSync(join(live,driver,"🧬️schema/🔣️.json"),"utf8")).definitions.Policy.const;
const history=await admission.readUnitHistoryV1(admission.unitHistoryPathV1(graphs));
const growth=gate.readStorageGrowthV1(graphs);
const GIB=2**30,oldCreditGiB=Number(process.argv[5]??5.66),hostFreeGiB=Number(process.argv[3]??26.73);
const budget=Number(process.argv[4]??26.52)*GIB-schema.storageReserveBytes;
const gib=(n:number)=>Math.round(n/GIB*100)/100;
const snapshots=plan.passes.map(pass=>{
 const map=(path:string)=>join(capture,relative(workspace,path));
 return {pass:{...pass,manifest:map(pass.manifest),packages:pass.packages.map(row=>({...row,manifest:map(row.manifest)}))},graph:JSON.parse(readFileSync(join(graphs,"l",`unit-graph-${pass.id}.json`),"utf8"))};
});
if(snapshots.length!==27||snapshots.reduce((n,x)=>n+x.pass.packages.length,0)!==73)throw Error("Captured Play closure mismatch");
for(const {pass,graph} of snapshots)if(planner.unitGraphClosuresV1(graph,pass).size!==pass.packages.length)throw Error(`Incomplete captured roots for ${pass.id}`);
for(const [poolQuantile,positive] of [[.95,false],[.5,false],[.95,true],[.5,true]] as const){
 const data=positive?new Map([...history].map(([key,rows])=>[key,rows.filter(row=>row.outputBytes>0)]).filter(([,rows])=>rows.length)):history;
 const present=new Map<string,Set<string>>();
 const estimates=snapshots.flatMap(({pass,graph})=>{
  const lane=`${pass.profile}|${pass.target}`,seen=present.get(lane)??new Set<string>();
  present.set(lane,seen);
  const footprint={quantile:admission.ADMISSION_POLICY_V1.quantile,poolQuantile,bounds:schema.unitFootprintBoundsBytes};
  return planner.componentBatchesV1(pass,graph,data,budget,footprint,seen,planner.passHistoryProfileV1(capture,pass))
   .map(row=>({...row,...gate.learnedBatchBytesV1(row,growth.get(gate.storageGrowthKeyV1(row.pass)))}));
 });
 const combined=estimates.reduce((n,row)=>n+row.bytes,0),max=Math.max(...estimates.map(row=>row.bytes));
 const planned=Math.max(max,combined*schema.upfrontPlanShareBasisPoints/10000);
 console.log(JSON.stringify({poolQuantile,positive,batches:estimates.length,rawGiB:gib(combined),maxGiB:gib(max),plannedGiB:gib(planned),balanceGiB:Math.round((hostFreeGiB+oldCreditGiB-gib(schema.storageReserveBytes)-gib(planned))*100)/100,largest:estimates.sort((a,b)=>b.bytes-a.bytes).slice(0,4).map(row=>[row.pass.id,gib(row.bytes)])}));
}
