import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
const g = new URL("./🗑️generated/", import.meta.url);
const read = (p:string) => readFileSync(new URL(p,g),"utf8");
const sha = (s:string) => Bun.SHA256.hash(s,"hex");
const transpile = (s:string) => new Bun.Transpiler({loader:"ts"}).transformSync(s);
async function modules() {
 const a=JSON.parse(read("bim-primary-cas-switch-adapter-stage/review.json"));
 const c=JSON.parse(read("bim-primary-owner-cas-stage/review.json"));
 const casText=read("bim-primary-owner-cas-stage/"+c.changes[0].after);
 expect(sha(casText)).toBe(c.changes[0].after);
 const cas=await import("data:text/javascript;base64,"+Buffer.from(transpile(casText)).toString("base64"));
 const ar=a.changes.find((x:any)=>x.path.endsWith("primary-cas-switch-adapter.ts"));
 const adapter=read("bim-primary-cas-switch-adapter-stage/"+ar.after);
 expect(sha(adapter)).toBe(ar.after);
 const api=new Function("PrimaryOwnerCasV1",transpile(adapter.replace(/^import[^\n]*\n/m,"").replaceAll("export function","function"))+";return {acquirePublishedPrimaryCasV1,readPublishedPrimaryCasV1};")(cas.PrimaryOwnerCasV1);
 const r=JSON.parse(read("bim-view-authority-switch-stage/review.json")),row=r.changes[0],source=read("bim-view-authority-switch-stage/"+row.after);
 expect(sha(source)).toBe(row.after);
 expect(r.baseReviewSha256).toBe("36c39c0ad47ceb6251a142f70263c0053c473e0de03a9e1f654b809493a74e9b");
 expect(r.requiresReviewSha256).toBe("b18a586b3cd06241bd931ad42028c6ca436bafc1f2929497b39cb1a196c41ddc");
 const publish=new Function("readPublishedPrimaryCasV1",transpile(source.replace(/^import[^\n]*\n/m,"").replace("export function","function"))+";return publishOrderedViewWithAuthorityV1;")(api.readPublishedPrimaryCasV1);
 return {api,publish,adapterReview:a};
}
test("receipt-bound switch view rechecks actual adapter ownership after resolution", async()=>{
 const {api,publish}=await modules(),app={id:"editor"},plugin={pluginId:"bim"},primary={pluginId:"old",instanceId:1,app:{id:"old"},viewState:{}},target={pluginId:"bim",instanceId:9,app,viewState:{marker:"next"}},original={...target},worker={},entry={session:original,plugin,clientInstanceId:"client",scope:{spaceId:"s",documentId:"d"},cancel:new AbortController()},receipt={live:true,current(){return this.live}},gate={live:true,busy:()=>true,hasPending:()=>true,capturePublished:(s:any)=>s===target?()=>gate.live:null},resolver=(s:any)=>s.viewState,ref={current:resolver},input={runtimeKey:"key",entry,worker,target,openingsRef:{current:new Map([["key",entry]])},workerRef:{current:worker},primaryRef:{current:primary},pluginsRef:{current:[{handle:plugin,manifest:{apps:[app]}}]},spawnedAppsRef:{current:[]},workspaces:{read:()=>undefined},resolverRef:ref,resolveView:resolver,gate};
 expect(publish(input,()=>{})).toBe(false);
 expect(api.acquirePublishedPrimaryCasV1(gate,target,plugin,receipt)).toBe(true);
 const sent:any[]=[];expect(publish(input,(view:any)=>sent.push(view))).toBe(true);expect(sent).toEqual([{marker:"next"}]);
 const revoke=(s:any)=>{receipt.live=false;return s.viewState};input.resolveView=revoke;ref.current=revoke;expect(publish(input,()=>{throw Error("stale post")})).toBe(false);
 receipt.live=true;expect(api.acquirePublishedPrimaryCasV1(gate,target,plugin,receipt)).toBe(true);
 const replace=(s:any)=>{api.acquirePublishedPrimaryCasV1(gate,target,plugin,receipt);return s.viewState};input.resolveView=replace;ref.current=replace;expect(publish(input,()=>{throw Error("reacquired post")})).toBe(false);
 gate.live=false;expect(publish(input,()=>{throw Error("retired gate")})).toBe(false);
});
test("source ordering prohibits claiming the switch receipt for initial transfer",()=>{
 const root=JSON.parse(read("bim-candidate-source-1625.json")).root+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/";
 const sw=read("bim-primary-cas-switch-adapter-stage/8ef5c5abdf1f1ce3dbc80bfedaad9d0a4b3d9d4e061086446fa9a8bd205e5b8a"),gate=readFileSync(root+"🔀️surface-switch/🟦️.ts","utf8"),open=readFileSync(root+"🗄️shell-uri-documents/🔸️open-document/🟦️.ts","utf8");
 expect(sw).toContain("receipt = await openDocumentRef.current(");
 expect(gate.indexOf("instanceId = await ports.createInstance")).toBeLessThan(gate.indexOf("const next: SessionAppSwitchSessionV1"));
 expect(sw.indexOf("publish();",sw.indexOf("retirementPublication:"))).toBeLessThan(sw.indexOf("acquirePublishedPrimaryCasV1(sessionSwitchGateRef.current"));
 expect(open.indexOf("postBrowserActorViewState(worker, entry, targetSession)")).toBeLessThan(open.indexOf("const actor = await socketActor"));
 using db=new Database(":memory:");const row=db.query("select ?1 < ?2 and ?2 < ?3 as permissible").get(1,2,3) as {permissible:number};expect(row.permissible).toBe(1);
});
