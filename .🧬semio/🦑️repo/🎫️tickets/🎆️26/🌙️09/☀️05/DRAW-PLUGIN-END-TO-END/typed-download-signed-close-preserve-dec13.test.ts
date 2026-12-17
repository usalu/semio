const token={receiver:0,operation:8n,generation:7n,sequence:2,attempt:1};
const payload=new TextEncoder().encode(JSON.stringify(["x.svg","image/svg+xml","identity",3]));
function fixture(outcome:"retired"|"unconfirmed") {
 let closed=0;const child={close(){closed++}},lifetime={},typedDownloads=new SignedDownloadCustody<object,object>();
 const row=typedDownloads.capture(token,payload,child,lifetime),abort=new AbortController(),signal=new AbortController();
 const session:any={child,lifetime,typedDownloads,closed:false,retire:()=>{},abort,artifact:{docAbort:signal,browserActorReservation:null},lease:{retirement:signal.signal},pendingUiPatch:null,renderedSurfaceRevisions:new Map(),pendingBackboneBeforeBinding:[],documentBinding:null};
 const hub:any={session,shell:{},lanes:{enqueueTurn:(work:any)=>work()}};const owner:any=new ReservationGuestRetirement(hub);owner.retireGuest=async()=>outcome;return {session,owner,child,row,closed:()=>closed};
}
test("unconfirmed native close keeps original child and all typed custody",async()=>{
 const x=fixture("unconfirmed");x.owner.close();expect(await x.session.retirement).toBe("unconfirmed");
 expect(x.session.child).toBe(x.child);expect(x.session.typedDownloads.find(token)).toBe(x.row);expect(x.session.abort.signal.aborted).toBe(false);expect(x.closed()).toBe(0);
});
test("confirmed native terminal releases exact owner and closes child",async()=>{
 const x=fixture("retired");x.owner.close();expect(await x.session.retirement).toBe("retired");
 expect(x.session.typedDownloads.size).toBe(0);expect(x.session.child).toBeNull();expect(x.session.abort.signal.aborted).toBe(true);expect(x.closed()).toBe(1);
});
