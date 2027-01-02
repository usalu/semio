import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
const generated=new URL("./🗑️generated/",import.meta.url),dir=new URL("bim-jco-pane-result-stage/",generated);
const read=(suffix:string)=>{const bytes=readFileSync(new URL("review.json",dir));const row=JSON.parse(bytes.toString()).changes.find((x:any)=>x.path.endsWith(suffix));expect(row).toBeDefined();const source=readFileSync(new URL(row.after,dir),"utf8");expect(Bun.SHA256.hash(source,"hex")).toBe(row.after);return source};
const compile=(s:string)=>"data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(s)).toString("base64");
const load=async()=>import(compile(read("pane-render-outcome.ts")));
const life={activationGeneration:4n,instanceId:3,guestLifetime:7n};
const request={lifetime:life,transitionSequence:3n,paneEpoch:3n,refreshId:9n,windowId:"plan",windowKindId:"plan"};
const receipt={lifetime:life,patchSequence:2n};
const frame={request,surface:{instance:3,surface:"plan"},revision:8n,patchReceipt:receipt};
const encoder=(x:any)=>{if(x.patchSequence===0n)throw Error("bad receipt");return new Uint8Array([4,3,7,2])};
test("JCO option and outcome variants normalize without treating spread as validation",async()=>{
 const {normalizePaneRenderOutcomeV1:n}=await load();
 expect(n(undefined,4n,encoder)).toBeUndefined();expect(n(null,4n,encoder)).toBeUndefined();expect(n({tag:"none"},4n,encoder)).toBeUndefined();
 for(const tag of ["refreshed","unchanged"]){const v={tag,val:frame};expect(n(v,4n,encoder)).toEqual(v);expect(n({tag:"some",val:v},4n,encoder)).toEqual(v)}
 for(const tag of ["pending","rejected"]){const v={tag,val:request};expect(n(v,4n,encoder)).toEqual(v)}
 const bridge=read("🌉️component-bridge-source/🟦️.ts");
 expect(bridge).toContain("normalizePaneRenderOutcomeV1.toString()");
 expect(bridge).toContain("paneRenderOutcome: normalizePaneRenderOutcomeV1(result.paneRenderOutcome, activationGeneration, encodeActorUiPatchReceipt)");
 expect(bridge).toContain("return { ...result,");
});
test("foreign, malformed and unsafe JCO values fail before the Worker sees them",async()=>{
 const {normalizePaneRenderOutcomeV1:n}=await load(),valid={tag:"refreshed",val:frame};
 for(const value of [
  {...valid,extra:true},{tag:"unknown",val:frame},{tag:"some",val:valid,extra:true},{tag:"none",val:null},
  {tag:"refreshed",val:{...frame,extra:true}},{tag:"refreshed",val:{...frame,request:{...request,refreshId:0n}}},
  {tag:"refreshed",val:{...frame,request:{...request,paneEpoch:BigInt(Number.MAX_SAFE_INTEGER)+1n}}},
  {tag:"refreshed",val:{...frame,request:{...request,transitionSequence:3}}},
  {tag:"refreshed",val:{...frame,request:{...request,lifetime:{...life,activationGeneration:5n}}}},
  {tag:"refreshed",val:{...frame,surface:{instance:4,surface:"plan"}}},
  {tag:"refreshed",val:{...frame,surface:{instance:3,surface:"other"}}},
  {tag:"refreshed",val:{...frame,revision:0n}},{tag:"refreshed",val:{...frame,revision:BigInt(Number.MAX_SAFE_INTEGER)+1n}},
  {tag:"refreshed",val:{...frame,patchReceipt:{...receipt,lifetime:{...life,guestLifetime:8n}}}},
  {tag:"refreshed",val:{...frame,patchReceipt:{...receipt,patchSequence:0n}}},
 ])expect(()=>n(value,4n,encoder)).toThrow();
 expect(()=>n(valid,5n,encoder)).toThrow();
});
test("JCO result survives to actual Worker proof decoder with exact lifetime and receipt",async()=>{
 const {normalizePaneRenderOutcomeV1:n}=await load();
 const root=JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json",generated),"utf8")).root;
 const receiptPath=pathToFileURL(root+"/🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts").href;
 const p=new URL("bim-pane-render-proof-stage/",generated),r=JSON.parse(readFileSync(new URL("review.json",p),"utf8")),row=r.changes.find((x:any)=>x.path.endsWith("/pane-render-proof.ts"));
 const source=readFileSync(new URL(row.after,p),"utf8").replace("../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts",receiptPath);
 const {readPaneRenderOutcome}=await import(compile(source));
 const mount={session:"session",sequence:3,type:"mount",windowId:"plan",kind:"plan",incarnation:"new"};
 const owner={scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"4",instanceId:3,lifetime:life,mount,paneEpoch:3n};
 const result=readPaneRenderOutcome({status:{tag:"idle"},paneRenderOutcome:n({tag:"some",val:{tag:"refreshed",val:frame}},4n,encoder)},owner,9n);
 expect(result).toEqual({kind:"fresh",lifetime:life,mount,paneEpoch:3n,surface:"plan",revision:8,receipt:[4,3,7,2]});
 expect(readPaneRenderOutcome({status:{tag:"idle"},paneRenderOutcome:n({tag:"refreshed",val:frame},4n,encoder)},owner,10n)).toBeNull();
});

test("injected helper remains self-contained when rendered into generated JavaScript",async()=>{
 const {normalizePaneRenderOutcomeV1:n}=await load();
 const {lift}=await import(compile("const normalizePaneRenderOutcomeV1 = "+n.toString()+"; export const lift = normalizePaneRenderOutcomeV1;"));
 const source={tag:"refreshed",val:frame};
 const lifted=lift(source,4n,encoder);
 expect(lifted).toEqual(source);
 expect(lifted).not.toBe(source);
 expect(lifted.val.request).not.toBe(request);
 expect(lifted.val.patchReceipt.lifetime).not.toBe(life);
});
test("full u64 receipt identities survive, but Worker-minted indices stop at safe integer",async()=>{
 const {normalizePaneRenderOutcomeV1:n}=await load();
 const max=0xffffffffffffffffn,safe=BigInt(Number.MAX_SAFE_INTEGER);
 const l={activationGeneration:max,instanceId:3,guestLifetime:max};
 const q={...request,lifetime:l,transitionSequence:safe,paneEpoch:safe,refreshId:safe};
 const v={tag:"refreshed",val:{...frame,request:q,revision:safe,patchReceipt:{lifetime:l,patchSequence:max}}};
 expect(n(v,max,encoder)).toEqual(v);
 for(const field of ["transitionSequence","paneEpoch","refreshId"])expect(()=>n({tag:"pending",val:{...q,[field]:safe+1n}},max,encoder)).toThrow();
 expect(()=>n({tag:"refreshed",val:{...v.val,revision:safe+1n}},max,encoder)).toThrow();
 expect(()=>n({tag:"rejected",val:{...q,lifetime:{...l,guestLifetime:max+1n}}},max,encoder)).toThrow();
});
test("SQLite independently checks internal pane and receipt identity",async()=>{
 const {Database}=await import("bun:sqlite");const db=new Database(":memory:");
 const row=db.query("SELECT ? = ? AND ? = ? AND ? = ? AND ? = ? AS exact");
 expect(row.get(3,3,"plan","plan","7","7","4","4")).toEqual({exact:1});
 expect(row.get(3,3,"plan","section","7","7","4","4")).toEqual({exact:0});
 expect(row.get(3,3,"plan","plan","7","8","4","4")).toEqual({exact:0});
 db.close();
});


test("staged bridge generator injects the real helper into parsable JavaScript",async()=>{
 const helper=compile(read("pane-render-outcome.ts"));
 const stub=compile(`
 export const originalOperationWorkerSource=()=>"",pluginStagedGuestSource=()=>"",actorCodecRuntimeSourceV1=()=>"",encodeActorInstanceLifecycle=()=>{},encodeActorUiPatchReceipt=()=>{},validateActorUiPatchPairing=()=>{},admitGuestChannelVersion=()=>{},guestTraceRecorder=()=>{},guestTraceValue=()=>{};
 export const ACTOR_INSTANCE_LIFECYCLE_MAXIMUM_BYTES=32,ACTOR_UI_PATCH_RECEIPT_MAXIMUM_BYTES=35,COMMAND_INGRESS_KINDS=["idle"],APP_CHANNEL_VERSION=1,PLUGIN_HOST_IMPORT="host",PLUGIN_HOST_SHIM_FILE="shim",GUEST_TRACE_MAXIMUM_CALLS=2,COMPONENT_RECEIPT_FILE="receipt";
 `);
 const bridge=read("🌉️component-bridge-source/🟦️.ts").replace(/from "([^"]+)"/g,(_,name)=>'from "'+(name==="./pane-render-outcome.ts"?helper:stub)+'"');
 const {pluginComponentBridgeSource}=await import(compile(bridge));
 const generatedSource=pluginComponentBridgeSource("factory");
 expect(generatedSource).toContain("function normalizePaneRenderOutcomeV1");
 expect(generatedSource).toContain("paneRenderOutcome: normalizePaneRenderOutcomeV1(result.paneRenderOutcome, activationGeneration, encodeActorUiPatchReceipt)");
 new Bun.Transpiler({loader:"js"}).transformSync(generatedSource);
});

test("language-independent transport vectors",async()=>{
 const {normalizePaneRenderOutcomeV1:n}=await load();
 const vectors=JSON.parse(readFileSync(new URL("./bim-jco-pane-result.vectors.json",import.meta.url),"utf8"));
 for(const v of vectors){const value={tag:v.tag,val:{...request,paneEpoch:BigInt(v.paneEpoch)}};
  if(v.valid)expect(n(value,4n,encoder)).toEqual(value);else expect(()=>n(value,4n,encoder)).toThrow();
 }
});
