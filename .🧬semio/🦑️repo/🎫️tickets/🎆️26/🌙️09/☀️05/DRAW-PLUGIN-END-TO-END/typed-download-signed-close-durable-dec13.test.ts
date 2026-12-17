const child={},lifetime={activationGeneration:1n,instanceId:0,guestLifetime:7n};
const accepted={kind:"accepted",lifetime,requestSequence:2,closeGeneration:4n};
const retired={...accepted,kind:"retired"};
test("exhausted batches resume later with exact accepted owner and no duplicate close",async()=>{
 const events:any[]=[];let polls=0;const session:any={child,lifetime,typedDownloads:{size:1}};
 const hub:any={session,patches:{captureUiPatch:()=>null},lanes:{async invokePoll(c:any,ev:any,_:any,check:any,closing:any){
   expect(c).toBe(child);expect(closing).toBe(true);check();events.push(ev);
   if(events.length===1)return {receipt:accepted,effects:[]};
   if(ev[0]?.tag==="instance-lifecycle-ack" && ev[0]?.val?.tag==="retired")return {effects:[]};
   if(events.length===2)return {effects:[]};
   polls++;return polls===4?{receipt:retired,effects:[]}:{effects:[]};
 }}};
 const owner:any=new ReservationGuestRetirement(hub);
 expect(await owner.retireGuest(child,lifetime)).toBe("retired");
 expect(events.filter(e=>e[0]?.tag==="instance-close")).toHaveLength(1);
 expect(events.filter(e=>e[0]?.tag==="instance-lifecycle-ack" && e[0]?.val?.tag==="accepted")).toHaveLength(1);
 expect(polls).toBe(4);
},5000);
test("uncertain crossing is not replayed or redirected",async()=>{
 const calls:any[]=[];const session:any={child,lifetime,typedDownloads:{size:1}};
 const hub:any={session,patches:{captureUiPatch:()=>null},lanes:{async invokePoll(_c:any,ev:any){calls.push(ev);if(calls.length===1)return {receipt:accepted,effects:[]};throw Error("transport uncertain")}}};
 const owner:any=new ReservationGuestRetirement(hub);
 expect(await owner.retireGuest(child,lifetime)).toBe("unconfirmed");
 await new Promise(resolve=>setTimeout(resolve,30));
 expect(calls).toHaveLength(2); expect(session.child).toBe(child); expect(session.lifetime).toBe(lifetime);
});
