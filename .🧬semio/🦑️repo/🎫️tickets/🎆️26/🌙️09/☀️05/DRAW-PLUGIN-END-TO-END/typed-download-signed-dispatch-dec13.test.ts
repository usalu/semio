const owner={scope:{spaceId:"survey",documentId:"terrain-grid"},verifiedSurfaceId:"terrain",appChannelVersion:25,activationGeneration:"12",instanceId:0,surfaceRevision:3};
const origin={receiver:0,operation:"18446744073709551615",generation:"9",sequence:2,attempt:3};
test("signed current owner sends exact token to funded child and carries its reply",async()=>{
 const calls:any[]=[];
 const child={async invoke(path:any,args:any){calls.push([path,args]);return {refusal:null,outcome:path[1]==="readTypedDownload"?{tag:"chunk",val:Uint8Array.from([1,2])}:"pending"};}};
 const session={pendingUiPatch:null,viewRefresh:null,child,closed:false,pollTail:Promise.resolve(),turnTail:Promise.resolve(),lease:{fields:()=>({scope:owner.scope,surface:{surfaceId:owner.verifiedSurfaceId,windowKindId:"terrain"}})},renderedSurfaceRevisions:new Map([["terrain",3]]),generation:12n,lastActionSequence:0};
 const hub:any={session,backbone:{assertDocumentOwnerCurrent(){}}};hub.lanes=new ReservationPollLanes(hub);const dispatch=new ReservationActionDispatch(hub);
 for(const [index,action] of ["read","retire"].entries()){
  const packet={...owner,actionSequence:index+1,kind:"browser-actor-action",payload:{kind:"typed-download",action,origin}};
  const reply=await dispatch.dispatchAction(packet as never);
  expect(parseBrowserActorActionResultV1(reply).typedDownload).toEqual({origin,action,result:action==="read"?{tag:"chunk",bytes:[1,2]}:{tag:"pending"}});
 }
 expect(calls.map(x=>x[0][1])).toEqual(["readTypedDownload","retireTypedDownload"]);
 expect(calls[0][1][0]).toEqual({...origin,operation:18446744073709551615n,generation:9n});
 const foreign={...owner,actionSequence:3,kind:"browser-actor-action",payload:{kind:"typed-download",action:"read",origin:{...origin,receiver:1}}};
 expect((await dispatch.dispatchAction(foreign as never)).outcome).toBe("rejected");
 expect(calls).toHaveLength(2);
});
