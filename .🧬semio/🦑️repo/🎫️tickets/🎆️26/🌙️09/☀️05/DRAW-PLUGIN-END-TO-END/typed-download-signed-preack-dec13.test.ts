const token={receiver:0,operation:8n,generation:7n,sequence:2,attempt:1};
const payload=new TextEncoder().encode(JSON.stringify(["x.svg","image/svg+xml","identity",3]));
const page={lane:9,token,payload};
const value={effects:[{tag:"send-message",val:{target:{tag:"shell",val:0},payload:new Uint8Array([1]),page}}]};
test("the actual effect loop captures exact owner before building its page ACK",async()=>{
 const child={},lifetime={},typedDownloads=new SignedDownloadCustody<object,object>(1);
 const session={child,lifetime,typedDownloads,localEffectTail:Promise.resolve(),localEffectFailure:null};
 const hub:any={session};const effects=new ReservationTurnEffects(hub);
 checkAck=()=>{expect(typedDownloads.find(token)?.child).toBe(child);expect(typedDownloads.find(token)?.lifetime).toBe(lifetime);};
 const result=await effects.routeTurnEffects(value as never,"ordinary");
 expect(result.acknowledgements).toHaveLength(1);
 expect(typedDownloads.size).toBe(1);
});
test("capture failure prevents ACK",async()=>{
 const session={child:{},lifetime:{},typedDownloads:new SignedDownloadCustody<object,object>(1),localEffectTail:Promise.resolve(),localEffectFailure:null};
 session.typedDownloads.capture({...token,attempt:2},payload,session.child,session.lifetime);
 const effects=new ReservationTurnEffects({session} as never);
 checkAck=()=>{throw new Error("ACK crossed despite full custody")};
 await expect(effects.routeTurnEffects(value as never,"ordinary")).rejects.toThrow("signed-download-custody-full");
});
