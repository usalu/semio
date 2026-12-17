test("close continues the exact accepted generation across bounded yielded batches",async()=>{
 const child={},lifetime={activationGeneration:1n,instanceId:0,guestLifetime:7n}, events:any[]=[];
 const accepted={kind:"accepted",lifetime,requestSequence:2,closeGeneration:4n};
 const retired={...accepted,kind:"retired"};let polls=0;
 const session:any={child,lifetime};
 const hub:any={session,patches:{captureUiPatch:()=>null},lanes:{async invokePoll(c:any,ev:any,_:any,check:any,closing:any){
   expect(c).toBe(child);expect(closing).toBe(true);check();events.push(ev);
   if(events.length===1)return {receipt:accepted,effects:[]};
   if(ev[0]?.tag==="instance-lifecycle-ack" && ev[0]?.val?.tag==="retired")return {effects:[]};
   if(events.length===2)return {effects:[]};
   polls++;return polls===3?{receipt:retired,effects:[]}:{effects:[]};
 }}};
 const owner:any=new ReservationGuestRetirement(hub);
 expect(await owner.retireGuest(child,lifetime)).toBe("retired");
 expect(events.filter(e=>e[0]?.tag==="instance-close")).toHaveLength(1);
 expect(events.filter(e=>e[0]?.tag==="instance-lifecycle-ack" && e[0]?.val?.tag==="accepted")).toHaveLength(1);
 expect(polls).toBe(3);
});
