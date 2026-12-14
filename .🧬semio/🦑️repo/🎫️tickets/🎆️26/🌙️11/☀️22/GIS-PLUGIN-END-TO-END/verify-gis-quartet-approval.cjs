const a=require("node:assert/strict"), fs=require("node:fs"), vm=require("node:vm");const {stripTypeScriptTypes}=require("node:module");
const s=fs.readFileSync(process.argv[2],"utf8");
const first=s.indexOf("  const offered ="), last=s.indexOf("\n\n  let ledgerAfter",first);
a.ok(first>=0&&last>first);
const excerpt=stripTypeScriptTypes(s.slice(first,last));
const jobId="1".repeat(32), proposalHash="a".repeat(64), target="semio.hub.gis-map-inference-preview/v1";
const proposal={hash:proposalHash,preview:{schema:target,jobId,proposalHash}};
const offered={jobId,state:"succeeded",cancelRequested:false,proposalState:"offered",events:[{kind:"offered"}],proposal};
const commit={applied:true,jobId,proposalHash,mutationId:"2".repeat(32),commandHash:"b".repeat(64)};
async function scenario(job,approved){
 const asserted=[], calls=[];
 const agentA={call:async(name,params)=>{
  a.equal(name,"inference_approve");a.equal(params.jobHandle,"test-handle");a.equal(params.proposalHash,proposalHash);
  calls.push(name);return calls.length===1?approved:{isError:true,content:[{type:'text',text:'approval already applied'}]};
 }};
 let error;
 try{await vm.runInNewContext("(async()=>{"+excerpt+"})()",{gisHandle:"test-handle",agentA,follow:async(_a,_h,until)=>{a.equal(until(job),true);return{job};},row:(_label,ok)=>asserted.push(ok)});}catch(err){error=err.message;}
 return{asserted,calls:calls.length,error};
}
(async()=>{
 for(const data of [{job:{proposalState:"approved"},commit,warnings:[]},{job:null,commit,warnings:["events-unavailable: interrupted"]}]){
  a.deepEqual(await scenario(offered,{structuredContent:data}),{asserted:[true,true,true],calls:2,error:undefined});
 }
 for(const job of [{...offered,cancelRequested:true},{...offered,proposalState:"stale"},{...offered,proposal:{hash:proposalHash}},{...offered,proposal:{...proposal,preview:{...proposal.preview,proposalHash:"9".repeat(64)}}}]){
  const r=await scenario(job,{});a.deepEqual(r.asserted,[false]);a.equal(r.calls,0);a.match(r.error,/actionable GIS proposal/);
 }
 for(const invalid of [{...commit,applied:false},{...commit,jobId:"3".repeat(32)},{...commit,proposalHash:"0".repeat(64)},{...commit,mutationId:"broken"}]){
  const r=await scenario(offered,{structuredContent:{job:{proposalState:"approved"},commit:invalid}});a.deepEqual(r.asserted,[true,false]);a.equal(r.calls,1);a.match(r.error,/applied approval receipt/);
 }
 const missingWarning=await scenario(offered,{structuredContent:{job:null,commit,warnings:[]}});a.deepEqual(missingWarning.asserted,[true,false,true]);
 console.log("11 actual harness cases passed: fresh, stale, absent or mismatched preview, missing event page, wrong receipt, and double approval.");
})().catch(err=>{console.error(err);process.exitCode=1;});