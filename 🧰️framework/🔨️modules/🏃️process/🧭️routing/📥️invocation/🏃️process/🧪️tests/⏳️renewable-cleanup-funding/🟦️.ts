import{expect}from"bun:test";
import{defineTestAdapter,type AdapterContext}from"@semio-tech/framework/test/adapter";
import{createIssuedResourceControlV1,createRenewableIssuedResourceControlV1,createScriptProcessEnvelope,readAcceptedPhysicalCleanupV1,withAcceptedPhysicalCleanupV1}from"../../🟦️.ts";
import{withFixtureRootEnvelopeV1}from"../🌱️fixture-root/🟦️.ts";
import{waitingDelayV1}from"../../🐕️watchdog/🟦️.ts";

type Funding={idleMilliseconds:number;maximumMilliseconds:number;reserveMilliseconds:number;bodyWindowMilliseconds:{minimum:number;maximum:number};waitMilliseconds:number};

const funding=(ctx:AdapterContext):Funding=>JSON.parse(new TextDecoder().decode(ctx.inputBytes("shared://⏳️renewable-cleanup-funding/🔣️.json")));

async function fundedBody(fixture:Funding){
 const projection={cutoffBeyondIdleWindow:false,cutoffWithinCommittedBounds:false,waitExceedsIdleWindow:fixture.waitMilliseconds>fixture.idleMilliseconds,bodyAliveAfterWait:false};
 await withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"fixture:renewable-cleanup",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
  const renewable=createRenewableIssuedResourceControlV1(createIssuedResourceControlV1(original,"fixture:renewable-cleanup",0),{idleMilliseconds:fixture.idleMilliseconds,maximumMilliseconds:fixture.maximumMilliseconds},0);
  await withAcceptedPhysicalCleanupV1(renewable,{version:1,kind:"native-image",resource:"fixture:renewable-cleanup",reserveMilliseconds:fixture.reserveMilliseconds},async(token,body)=>{
   const facts=readAcceptedPhysicalCleanupV1(token),window=facts.bodyDeadlineEpochMilliseconds!-facts.acceptedAtEpochMilliseconds;
   projection.cutoffBeyondIdleWindow=window>fixture.idleMilliseconds;
   projection.cutoffWithinCommittedBounds=window>=fixture.bodyWindowMilliseconds.minimum&&window<=fixture.bodyWindowMilliseconds.maximum;
   await waitingDelayV1(fixture.waitMilliseconds);
   projection.bodyAliveAfterWait=body.remainingMilliseconds()!>0&&projection.cutoffBeyondIdleWindow;
  });
 });
 expect(projection.cutoffWithinCommittedBounds).toBe(true);
 return projection;
}

const lawOf=(f:Funding)=>{const cutoff=f.maximumMilliseconds-f.reserveMilliseconds,beyond=cutoff>f.idleMilliseconds,waits=f.waitMilliseconds>f.idleMilliseconds;return{cutoffBeyondIdleWindow:beyond,cutoffWithinCommittedBounds:cutoff>=f.bodyWindowMilliseconds.minimum&&cutoff<=f.bodyWindowMilliseconds.maximum,waitExceedsIdleWindow:waits,bodyAliveAfterWait:beyond&&waits};};

export default defineTestAdapter({implementation:"typescript",scenarios:{
 "publication-waits-longer-than-the-idle-window":{subject:async ctx=>{const fixture=funding(ctx);expect(await fundedBody(fixture)).toEqual(lawOf(fixture));return{projection:true};}},
}});
