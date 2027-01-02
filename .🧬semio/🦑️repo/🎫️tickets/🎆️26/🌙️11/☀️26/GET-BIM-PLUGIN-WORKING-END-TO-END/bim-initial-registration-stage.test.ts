import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
const g=new URL("./🗑️generated/",import.meta.url),read=(p:string)=>readFileSync(new URL(p,g),"utf8"),tr=(s:string)=>new Bun.Transpiler({loader:"ts"}).transformSync(s);
test("real staged registration and socket callbacks preserve exact initial ownership",async()=>{
 const review=JSON.parse(read("bim-initial-registration-stage-v8/review.json")),src=(suffix:string)=>{const row=review.changes.find((x:any)=>x.path.endsWith(suffix));expect(row).toBeDefined();const s=read("bim-initial-registration-stage-v8/"+row.after);expect(Bun.SHA256.hash(s,"hex")).toBe(row.after);return s},helper=src("initial-opening-view.ts"),hook=src("registers-and-context-menu/🟦️.tsx"),open=src("open-document/🟦️.ts");
 const mod=await import("data:text/javascript;base64,"+Buffer.from(tr(helper)).toString("base64"));
 const start=hook.indexOf("  const postBrowserActorViewState = useCallback("),end=hook.indexOf("\n\n  const sessionIdentity",start);expect(start).toBeGreaterThan(-1);expect(end).toBeGreaterThan(start);
 const hookBody=hook.slice(start,end)+"\nreturn postBrowserActorViewState;";
 const begin=open.indexOf("socket: async () => {"),finish=open.indexOf("\n        retire: () => {",begin);expect(begin).toBeGreaterThan(-1);expect(finish).toBeGreaterThan(begin);const socketCode="return ({"+open.slice(begin,finish).replace(/,\s*$/,"")+"}).socket;";
 const frozen=JSON.parse(read("bim-candidate-source-1625.json")).root+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts",f=readFileSync(frozen,"utf8"),a=f.indexOf("export async function runDocumentOpeningAttemptV1"),b=f.indexOf("\n}\n",a)+2;expect(a).toBeGreaterThan(-1);
 const run=new Function(tr(f.slice(a,b).replace("export async function","async function"))+";return runDocumentOpeningAttemptV1;")();
 const c0=open.indexOf("close: () => {",finish),c1=open.indexOf("\n        detach:",c0),closeCode="return ({"+open.slice(c0,c1).replace(/,\s*$/,"")+"}).close;";expect(c0).toBeGreaterThan(-1);const j=f.indexOf("export function settleDocumentOpeningReplacementV1"),k=f.indexOf("\n}\n",j)+2;const settle=new Function(tr(f.slice(j,k).replace("export function","function"))+";return settleDocumentOpeningReplacementV1;")();
 using db=new Database(":memory:");
 for(const mode of ["scoped","unscoped","space-index","stale-callback","cancel-before","replace-after-open","scope-after-open","view-throw","missing-cancel","replace-cancel"]){
  const events:any[]=[],app={id:"app"},plugin={pluginId:"bim"},session={pluginId:"bim",instanceId:3,app,viewState:{pane:"plan"}},entry:any={session,plugin,clientInstanceId:"client",scope:mode==="unscoped"?undefined:{spaceId:"s",documentId:"doc"},cancel:new AbortController(),creationMount:null,rejectReady:()=>{},replacements:{invalidate:()=>{}},port:null},runtimeKey="key",request={kind:"open",clientInstanceId:"client",documentId:"doc"},openingsRef={current:new Map([[runtimeKey,entry]])},worker:any={postMessage:(message:any)=>{events.push(message.wire);if(mode==="view-throw" && message.wire.kind==="browser-actor-view-state")throw Error("worker unavailable");if(mode==="replace-after-open" && message.wire.kind==="open")openingsRef.current.set(runtimeKey,{...entry});if(mode==="scope-after-open" && message.wire.kind==="open")entry.scope.spaceId="other";if(mode==="replace-cancel" && message.wire.kind==="open")entry.cancel=new AbortController()}},workerRef={current:worker},resolved=(s:any)=>s.viewState,resolverRef={current:resolved};
  if(mode==="stale-callback")resolverRef.current=()=>({pane:"committed"});if(mode==="cancel-before")entry.cancel.abort();if(mode==="missing-cancel")entry.cancel=undefined;
  const post=new Function("useCallback","publishInitialOpeningViewV1","resolverRef","resolvedTargetViewState","openDocumentSessionsRef","backboneWorkerRef","encodeBackboneWorkerRequest",tr(hookBody))((fn:any)=>fn,mod.publishInitialOpeningViewV1,resolverRef,resolved,openingsRef,workerRef,(x:any)=>x);
  const current=()=>openingsRef.current.get(runtimeKey)===entry&&entry.cancel?.signal.aborted!==true;
  const socket=new Function("expectsSocketActor","scope","ref","worker","request","entry","targetSession","runtimeKey","clientInstanceId","current","postBrowserActorViewState","encodeBackboneWorkerRequest","socketActor","sealed","sealedInstancesRef","shown","plugin","showTransientNoticeRef","hubActorConnectingTextV1","uiLocaleRef",tr(socketCode))(mode!=="space-index" && mode!=="unscoped",entry.scope,{documentId:"doc"},worker,request,entry,session,runtimeKey,"client",current,post,(x:any)=>x,null,false,{},session,plugin,{},()=>"",{});
  const parked={key:runtimeKey,next:entry,previous:undefined,superseded:[]},actor={current:new Map()},close=new Function("reopening","sealed","sealedInstancesRef","plugin","shown","entry","settleDocumentOpeningReplacementV1","openDocumentSessionsRef","parked","browserActorUiByRuntimeKeyRef","runtimeKey","clientInstanceId","retireBrowserActorUi",tr(closeCode))(null,false,{},plugin,session,entry,settle,openingsRef,parked,actor,runtimeKey,"client",()=>{});
  let closed=0,retired=0;let result=false;try{result=await run({deadlineMs:1000,current,superseded:()=>false,socket,attach:async()=>{},commit:()=>{},close:()=>{closed++;close()},retire:()=>{retired++},detach:async()=>{}})}catch(error){if(mode==="scoped"||mode==="unscoped"||mode==="space-index"||mode==="stale-callback")throw error}
  const expected=(db.query("select ?1 in (0,1,2,3) as ok").get(["scoped","unscoped","space-index","stale-callback","cancel-before","replace-after-open","scope-after-open","view-throw","missing-cancel","replace-cancel"].indexOf(mode)) as any).ok===1;
  expect(result,mode).toBe(expected);expect(retired,mode).toBe(1);expect(closed,mode).toBe(expected?0:1);
  if(mode==="stale-callback")expect(events[1].viewState).toEqual({pane:"committed"});
  if(mode==="scoped" || mode==="space-index" || mode==="stale-callback")expect(events.map(x=>x.kind)).toEqual(["open","browser-actor-view-state"]);
  if(mode==="unscoped")expect(events.map(x=>x.kind)).toEqual(["open"]);
  if(mode==="cancel-before" || mode==="missing-cancel")expect(events).toEqual([]);
  if(mode==="view-throw"){expect(events.map(x=>x.kind)).toEqual(["open","browser-actor-view-state","close"]);expect(events[2].clientInstanceId).toBe("client")}
  if(mode==="replace-after-open" || mode==="scope-after-open" || mode==="replace-cancel"){ expect(events.map(x=>x.kind)).toEqual(["open","close"]);expect(events[1]).toEqual({kind:"close",documentId:"doc",clientInstanceId:"client",spaceId:"s"});}
 }
});

test("review preimages match the frozen source and all later approved ancestors",async()=>{
 const {repairedSuccessorSourceLayersV1}=await import("./bim-repaired-release-layers.ts"),{join}=await import("node:path"),review=JSON.parse(read("bim-initial-registration-stage-v8/review.json")),root=JSON.parse(read("bim-candidate-source-1625.json")).root;
 expect(Bun.SHA256.hash(read("bim-initial-registration-stage-v8/review.json"),"hex")).toBe("4323c9a68b734c9b329f59dc0feefa52ad9f78bc9bbf32d36eaa790a0cce49bc");
 expect(review.baseReviewSha256).toBe("06776a145f4f1e88c29806ead102f4a5f954554510b58010bd0958666a600d2a");
 const ticket=import.meta.dirname,selection=JSON.parse(read("bim-release-selection-r09.json")),layers=repairedSuccessorSourceLayersV1(ticket,selection.reviewPin);
 const combinedBytes=read("bim-picked-file-cleanup-b20bc1c4203971346b99.json");expect(Bun.SHA256.hash(combinedBytes,"hex")).toBe("b20bc1c4203971346b99a2dd8ccbd1100671b126dc302af3e03d758b5527d923");const combined=JSON.parse(combinedBytes);
 for(const row of review.changes){expect(combined.changes.some((x:any)=>x.path===row.path)).toBe(false);const source=Bun.file(join(root,row.path));if(row.before===null)expect(await source.exists()).toBe(false);else expect(Bun.SHA256.hash(await source.arrayBuffer(),"hex")).toBe(row.before);
 for(const layer of [...layers.slice(1,5),layers[6]]){const bytes=readFileSync(layer.review);expect(Bun.SHA256.hash(bytes,"hex")).toBe(layer.reviewPin);expect(JSON.parse(bytes.toString()).changes.some((x:any)=>x.path===row.path)).toBe(false)}}
});

test("resolver ownership advances only on a committed layout effect",()=>{
 const r=JSON.parse(read("bim-initial-registration-stage-v8/review.json")),row=r.changes.find((x:any)=>x.path.endsWith("registers-and-context-menu/🟦️.tsx")),s=read("bim-initial-registration-stage-v8/"+row.after),a=s.indexOf("  const resolverRef = useRef(resolvedTargetViewState);"),b=s.indexOf("  const postBrowserActorViewState = useCallback(",a);expect(a).toBeGreaterThan(-1);
 const body=tr(s.slice(a,b)+"return resolverRef;"),old=()=>1,next=()=>2,ref={current:old},effects:(()=>void)[]=[];
 const render=new Function("useRef","useLayoutEffect","resolvedTargetViewState",body);
 expect(render(()=>ref,(f:any)=>effects.push(f),next)).toBe(ref);expect(ref.current).toBe(old);effects[0]!();expect(ref.current).toBe(next);
});
test("staged helper and actual producer/socket excerpts typecheck with real optional opening fields",async()=>{
 const ts=await import("typescript"),r=JSON.parse(read("bim-initial-registration-stage-v8/review.json")),src=(suffix:string)=>read("bim-initial-registration-stage-v8/"+r.changes.find((x:any)=>x.path.endsWith(suffix)).after),helper=src("initial-opening-view.ts").replace("export function","function"),hook=src("registers-and-context-menu/🟦️.tsx"),open=src("open-document/🟦️.ts"),a=hook.indexOf("  const postBrowserActorViewState = useCallback("),b=hook.indexOf("\n\n  const sessionIdentity",a),p=open.indexOf("          if (scope === undefined || !expectsSocketActor)"),q=open.indexOf("          const actor = await socketActor;",p);expect(a).toBeGreaterThan(-1);expect(p).toBeGreaterThan(-1);
 const pre=`export {}; type ActiveSession = Readonly<{pluginId:string;instanceId:number;app:{id:string};viewState:{pane:string}}>;
 type OpenDocumentSession = {session:ActiveSession;plugin:object;clientInstanceId:string;scope?:{spaceId:string;documentId:string};cancel?:AbortController};
 type BackboneWorkerRequest = ({kind:"open";clientInstanceId?:string;documentId:string}) | {kind:"close";documentId:string;clientInstanceId?:string;spaceId?:string} | {kind:"browser-actor-view-state";clientInstanceId:string;scope:{spaceId:string;documentId:string};viewState:{pane:string}};
 declare function useCallback<T extends Function>(fn:T,deps:readonly unknown[]):T;
 declare function encodeBackboneWorkerRequest(request:BackboneWorkerRequest):Uint8Array;
 declare const resolverRef:{current:(s:ActiveSession)=>{pane:string}},resolvedTargetViewState:(s:ActiveSession)=>{pane:string},openDocumentSessionsRef:{current:Map<string,OpenDocumentSession>},backboneWorkerRef:{current:Worker|null};
 `;
 const transaction=`function verify(worker:Worker,entry:OpenDocumentSession,targetSession:ActiveSession,scope:{spaceId:string;documentId:string}|undefined,expectsSocketActor:boolean,ref:{documentId:string},clientInstanceId:string,runtimeKey:string,current:()=>boolean) { const request: BackboneWorkerRequest={kind:"open",documentId:ref.documentId,clientInstanceId};`+open.slice(p,q)+"}";
 const text=pre+helper+"\n"+hook.slice(a,b)+"\n"+transaction,name="/__bim_initial_registration_typecheck__.ts",opts={strict:true,noEmit:true,skipLibCheck:true,target:ts.ScriptTarget.ES2022,lib:["lib.es2022.d.ts","lib.dom.d.ts"],types:[] as string[]},host=ts.createCompilerHost(opts),get=host.getSourceFile.bind(host),exists=host.fileExists.bind(host),readFile=host.readFile.bind(host);host.fileExists=(f:string)=>f===name||exists(f);host.readFile=(f:string)=>f===name?text:readFile(f);host.getSourceFile=(f:string,v:any,...rest:any[])=>f===name?ts.createSourceFile(f,text,v,true):get(f,v,...rest);
 const diagnostics=ts.getPreEmitDiagnostics(ts.createProgram([name],opts,host)).map((d:any)=>ts.flattenDiagnosticMessageText(d.messageText,"\n"));expect(diagnostics).toEqual([]);
});

test("frozen Worker dispatch closes only the addressed opening owner",()=>{
 const root=JSON.parse(read("bim-candidate-source-1625.json")).root+"/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts",s=readFileSync(root,"utf8"),a=s.indexOf("function validDocumentOpeningAttemptId"),b=s.indexOf("\n}\n",s.indexOf("function dispatchBackboneWorkerRequest",a))+2;expect(a).toBeGreaterThan(-1);
 const owners=new Map(),events:any[]=[],key=(x:any)=>x.kind==="hub"?x.spaceId+":"+x.documentId:"local:"+x.documentId,hubBinding=(x:any)=>x.bindings?.find((b:any)=>b.kind==="hub")??null,configKey=(x:any)=>{const h=hubBinding(x);return key(h?{...h,documentId:x.documentId}:{kind:"local",documentId:x.documentId})};
 const dispatch=new Function("documentExecutionOwners","documentRuntimeKeyV1","hubBinding","documentRuntimeKeyForConfig","handleTsRequest","encodeBackboneWorkerRequest","post","artifactState",tr(s.slice(a,b))+";return dispatchBackboneWorkerRequest;")(owners,key,hubBinding,configKey,(x:any)=>events.push(x),(x:any)=>x,()=>{},()=>undefined);
 const old="12345678-1234-4123-8123-123456789012",next="12345678-1234-4123-8123-123456789013",base={kind:"open",documentId:"doc",bindings:[{kind:"hub",spaceId:"s"}]};
 dispatch({...base,clientInstanceId:old},null);dispatch({...base,clientInstanceId:next},null);events.length=0;
 dispatch({kind:"close",documentId:"doc",spaceId:"s",clientInstanceId:old},null);expect(events).toEqual([]);expect(owners.get("s:doc").clientInstanceId).toBe(next);
 dispatch({kind:"close",documentId:"doc",spaceId:"other",clientInstanceId:next},null);expect(owners.get("s:doc").clientInstanceId).toBe(next);events.length=0;
 dispatch({kind:"close",documentId:"doc",spaceId:"s",clientInstanceId:next},null);expect(events.map(x=>x.kind)).toEqual(["close"]);expect(owners.has("s:doc")).toBe(false);
});
