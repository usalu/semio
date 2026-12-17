const owner={scope:{spaceId:"survey",documentId:"terrain-grid"},verifiedSurfaceId:"terrain",appChannelVersion:25,activationGeneration:"12",instanceId:0,surfaceRevision:3};
const origin={receiver:0,operation:"8",generation:"9",sequence:2,attempt:3};
test("accepted custody wakes the exact child before returning and pending does not",async()=>{
 const calls:any[]=[];let completed=false;
 const child={async invoke(path:any,args:any){calls.push([path,args]);if(path[0]==="reactor")return {status:{tag:"idle"},effects:[]};return {refusal:null,outcome:completed?"accepted":"pending"};}};
 const session={pendingUiPatch:null,viewRefresh:null,child,closed:false,pollTail:Promise.resolve(),turnTail:Promise.resolve(),lease:{fields:()=>({scope:owner.scope,surface:{surfaceId:owner.verifiedSurfaceId,windowKindId:"terrain"}})},renderedSurfaceRevisions:new Map([["terrain",3]]),generation:12n,lastActionSequence:0};
 let drove=0;const hub:any={session,backbone:{assertDocumentOwnerCurrent(){}},patches:{async driveTurnResult(value:any,captured:any,check:any){expect(captured).toBe(child);check();expect(value.status.tag).toBe("idle");drove++;}}};hub.lanes=new ReservationPollLanes(hub);const dispatch=new ReservationActionDispatch(hub);
 const packet=(n:number)=>({...owner,actionSequence:n,kind:"browser-actor-action",payload:{kind:"typed-download",action:"retire",origin}});
 expect((await dispatch.dispatchAction(packet(1) as never)).outcome).toBe("guest-applied");
 expect(drove).toBe(0);
 completed=true;
 expect((await dispatch.dispatchAction(packet(2) as never)).outcome).toBe("guest-applied");
 expect(drove).toBe(1);
 expect(calls.map(x=>x[0].join("."))).toEqual(["jobs.retireTypedDownload","jobs.retireTypedDownload","reactor.poll"]);
 expect(calls[2][1][0]).toEqual([{tag:"wake"}]);
});
