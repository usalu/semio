import{expect}from"bun:test";
import Ajv from"ajv";
import{defineTestAdapter,type AdapterContext}from"@semio-tech/framework/test/adapter";
import{createScriptProcessEnvelope,createIssuedResourceControlV1,createRequestedIssuedResourceControlV1,readIssuedScriptProcessEnvelopeV1,withIssuedResourceControlV1,withIssuedResourceOperationV1,withScriptInvocationSignalV1,withScriptProcessEnvelope}from"../../🟦️.ts";
import{withFixtureRootEnvelopeV1}from"../🌱️fixture-root/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../🔒️leases/🎛️control/🟦️.ts";
import schema from"../🧬️schema/🌊️drain.json";

type Row={scope:"process"|"control";hops:number;expected:"joined"|"joined-or-refused"};

const key=(row:Row)=>`${row.scope}-${row.hops}`;

function rows(ctx:AdapterContext,joined:boolean):Row[]{
 const corpus=JSON.parse(new TextDecoder().decode(ctx.inputBytes("shared://🌊️drain/🔣️.json"))) as{cases:Row[]};
 expect(new Ajv({strict:true}).validate(schema,corpus)).toBe(true);
 return corpus.cases.filter(row=>(row.expected==="joined")===joined);
}

const lawOf=(selected:readonly Row[])=>Object.fromEntries(selected.map(row=>[key(row),{orphans:0,outcome:row.expected,admissible:row.expected==="joined"?["late-end"]:["late-end","late-refused"]}]));
const TOP_LEVEL_LAW={"top-level control":"refused","top-level loan":"refused","nested envelope":"refused","owner operation":"admitted","owner narrowing":"admitted"};
const CANCELLED_LAW={admitted:0,refusedWithReason:1,joined:1};

async function joins(selected:readonly Row[]){
 const projection:Record<string,{orphans:number;outcome:string;admissible:string[]}>={};
 for(const row of selected){
  const events:string[]=[],note=(name:string)=>{events.push(name);};
  const start=(control:ResourceLeaseControl)=>{void withIssuedResourceOperationV1(control,async()=>{await new Promise<void>(done=>setImmediate(done));note("first-end");}).then(async()=>{
   for(let step=0;step<row.hops;step++)await null;
   try{await withIssuedResourceOperationV1(control,async()=>{await new Promise<void>(done=>setTimeout(done,20));note("late-end");});}catch{note("late-refused");}
  });};
  await withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"fixture:drain",maximumElapsedMilliseconds:0},{fixture:"drain"},Date.now()),async original=>{
   if(row.scope==="process"){start(createIssuedResourceControlV1(original,"fixture:drain",0));return;}
   await withIssuedResourceControlV1(original,"fixture:drain-loan",0,async loan=>{start(createRequestedIssuedResourceControlV1(loan,0));});
   note("settled");
  });
  if(row.scope==="process")note("settled");
  await new Promise<void>(done=>setTimeout(done,80));
  const settled=events.indexOf("settled"),orphans=events.filter((name,index)=>name==="late-end"&&index>settled).length,names=events.filter(name=>name==="late-end"||name==="late-refused").join(",");
  expect(orphans,JSON.stringify(row)).toBe(0);
  expect(names,JSON.stringify(row)).not.toBe("");
  if(row.expected==="joined")expect(names,JSON.stringify(row)).toBe("late-end");
  const admissible=["late-end","late-refused"].filter(name=>row.expected==="joined"?name==="late-end":true);
  expect(admissible,JSON.stringify(row)).toContain(names);
  projection[key(row)]={orphans,outcome:row.expected,admissible};
 }
 return projection;
}

async function topLevel(){
 const outcomes:Record<string,string>={};
 await withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"fixture:drain-top",maximumElapsedMilliseconds:0},{fixture:"drain"},Date.now()),async original=>{
  const owner=createIssuedResourceControlV1(original,"fixture:drain-owner",0),attempt=async(name:string,run:()=>unknown)=>{try{await run();outcomes[name]="admitted";}catch{outcomes[name]="refused";}};
  void withIssuedResourceOperationV1(owner,async()=>{
   await new Promise<void>(done=>setImmediate(done));
   await attempt("top-level control",()=>createIssuedResourceControlV1(original,"fixture:late-top",0));
   await attempt("top-level loan",()=>withIssuedResourceControlV1(original,"fixture:late-loan",0,async()=>{}));
   await attempt("nested envelope",()=>withScriptProcessEnvelope(readIssuedScriptProcessEnvelopeV1(original),async()=>{}));
   await attempt("owner operation",()=>withIssuedResourceOperationV1(owner,async()=>{}));
   await attempt("owner narrowing",()=>createRequestedIssuedResourceControlV1(owner,0));
  });
 });
 return outcomes;
}

async function cancelled(){
 const reason=Error("fixture cancellation"),cancellation=new AbortController(),events:string[]=[];let late:unknown;
 await expect(withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"fixture:drain-cancel",maximumElapsedMilliseconds:0},{fixture:"drain"},Date.now()),async original=>{
  await expect(withScriptInvocationSignalV1(original,cancellation.signal,async alias=>{
   const owner=createIssuedResourceControlV1(alias,"fixture:drain-cancel-owner",0);
   void withIssuedResourceOperationV1(owner,async()=>{
    await new Promise<void>(done=>setImmediate(done));cancellation.abort(reason);
    try{await withIssuedResourceOperationV1(owner,async()=>{events.push("admitted");});}catch(error){late=error;}
    events.push("first-end");
   }).catch(()=>{});
  })).rejects.toBe(reason);
 })).rejects.toBe(reason);
 return{admitted:events.filter(name=>name==="admitted").length,refusedWithReason:late===reason?1:0,joined:events.filter(name=>name==="first-end").length};
}

export default defineTestAdapter({implementation:"typescript",scenarios:{
 "work-accepted-beneath-a-live-owner-is-joined":{subject:async ctx=>{const selected=rows(ctx,true);expect(await joins(selected)).toEqual(lawOf(selected));return{projection:true};}},
 "admission-after-the-join-is-refused":{subject:async ctx=>{const selected=rows(ctx,false);expect(await joins(selected)).toEqual(lawOf(selected));return{projection:true};}},
 "draining-original-admits-only-beneath-a-live-owner":{subject:async()=>{expect(await topLevel()).toEqual(TOP_LEVEL_LAW);return{projection:true};}},
 "cancelling-a-draining-original-closes-admission":{subject:async()=>{expect(await cancelled()).toEqual(CANCELLED_LAW);return{projection:true};}},
}});
