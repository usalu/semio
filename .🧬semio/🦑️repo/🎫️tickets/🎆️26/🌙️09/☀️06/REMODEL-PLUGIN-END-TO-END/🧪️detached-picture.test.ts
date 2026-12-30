import { expect, test, vi } from "vitest";
import Ajv from "ajv";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { savedPictureV1, withSavedPictureDocumentV1, withSavedWindowSurfaceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🖼️thumbnail/🌐️browser/saved-picture.ts";
import { withDetachedWorldSceneV1, withSavedWorldSceneV1, withSavedInlineWorldSceneV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🖼️thumbnail/🌐️browser/saved-world.ts";
import fixture from "./🧫️detached-picture.json";
import inlineFixture from "./🧫️detached-inline-world.json";
vi.mock("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🚚️lifecycle/🟦️.ts", () => ({ receiveMediaExportBytes: async (_request: unknown, sink: {begin(info: unknown, total: number): void; page(bytes: Uint8Array, completed: number, total: number): void}) => { sink.begin(null, 3); sink.page(Uint8Array.from([4,5,6]), 3, 3); return true; } }));


test("detached saved archive is lent only to its owner and retired after every outcome", async () => {
 expect(new Ajv().validate({type:"object",required:["pack","root","source","detached"],properties:{pack:{type:"array",items:{type:"integer",minimum:0,maximum:255}},root:{type:"string"},source:{type:"integer"},detached:{type:"integer"}},additionalProperties:false},fixture)).toBe(true);
 const saved=encodeDocumentArchiveBytes({parent_pack:Uint8Array.from(fixture.pack),parent_spr:new Uint8Array(),members:[]});
 let owner=fixture.root, revision=3n;
 const handle={ createApp:vi.fn(async()=>fixture.detached), destroyApp:vi.fn(async()=>{}), loadAppDocumentArchive:vi.fn(async(_id:number,archive:{parent_pack:Uint8Array})=>expect([...archive.parent_pack]).toEqual(fixture.pack)), readAppDocumentIdentity:vi.fn(async(id:number)=>({app_instance_id:id,parent_document_id:owner,base_revision:revision})) };
 const run=(signal:AbortSignal,work:(id:number)=>Promise<string>)=>withSavedPictureDocumentV1({handle:handle as never,appId:"editor",instanceId:fixture.source,saved,signal},work);
 expect(await run(new AbortController().signal,async id=>{expect(id).toBe(fixture.detached);return "drawn"})).toBe("drawn");
 expect(handle.destroyApp).toHaveBeenCalledWith(fixture.detached);
 let finish!:(value:string)=>void; const controller=new AbortController(), pending=run(controller.signal,()=>new Promise(resolve=>{finish=resolve}));
 await vi.waitFor(()=>expect(finish).toBeDefined()); controller.abort(); finish("late"); expect(await pending).toBeNull();
 const stale=run(new AbortController().signal,async()=>{owner="other";return "wrong"}); await expect(stale).rejects.toThrow("thumbnail.document-owner");
 expect(handle.destroyApp).toHaveBeenCalledTimes(3);
});


test("the existing saved-picture producer uses the owned detached instance", async () => {
 const saved=encodeDocumentArchiveBytes({parent_pack:Uint8Array.from(fixture.pack),parent_spr:new Uint8Array(),members:[]});
 const handle={ createApp:vi.fn(async()=>fixture.detached),destroyApp:vi.fn(async()=>{}),loadAppDocumentArchive:vi.fn(async()=>{}),readAppDocumentIdentity:vi.fn(async(id:number)=>({app_instance_id:id,parent_document_id:fixture.root,base_revision:1n})) };
 const result=await savedPictureV1({handle:handle as never,appId:"editor",instanceId:fixture.source,saved,signal:new AbortController().signal,picture:{port:"picture",mediaType:"image/png"}});
 expect([...result!]).toEqual([4,5,6]); expect(handle.loadAppDocumentArchive).toHaveBeenCalledOnce(); expect(handle.destroyApp).toHaveBeenCalledWith(fixture.detached);
});


test("refuses a foreign or changed detached instance and retires a failed load", async () => {
 const saved=encodeDocumentArchiveBytes({parent_pack:Uint8Array.from(fixture.pack),parent_spr:new Uint8Array(),members:[]});
 let mode="foreign", calls=0;
 const handle={ createApp:vi.fn(async()=>fixture.detached),destroyApp:vi.fn(async()=>{}),loadAppDocumentArchive:vi.fn(async()=>{if(mode==="load-fail")throw Error("load failed")}),readAppDocumentIdentity:vi.fn(async(id:number)=>({app_instance_id:id,parent_document_id:id===fixture.detached && mode==="foreign"?"other":fixture.root,base_revision:id===fixture.detached && mode==="changed" && ++calls>1?2n:1n})) };
 const use=vi.fn(async()=>"drawn"); const run=()=>withSavedPictureDocumentV1({handle:handle as never,appId:"editor",instanceId:fixture.source,saved,signal:new AbortController().signal},use);
 await expect(run()).rejects.toThrow("thumbnail.document-owner"); expect(use).not.toHaveBeenCalled();
 mode="changed"; await expect(run()).rejects.toThrow("thumbnail.document-owner");
 mode="load-fail"; await expect(run()).rejects.toThrow("load failed"); expect(handle.destroyApp).toHaveBeenCalledTimes(3);
});


test("detached window lease stays current through use and closes before its instance", async () => {
 const saved=encodeDocumentArchiveBytes({parent_pack:Uint8Array.from(fixture.pack),parent_spr:new Uint8Array(),members:[]});
 const steps:string[]=[]; let current=true; const target={key:"model",hash:"native:1"};
 const lease={current:()=>current,signal:new AbortController().signal,source:{},close:vi.fn(async()=>{steps.push("close");current=false;})};
 const handle={ createApp:vi.fn(async()=>fixture.detached),destroyApp:vi.fn(async()=>{steps.push("destroy")}),loadAppDocumentArchive:vi.fn(async()=>{}),readAppDocumentIdentity:vi.fn(async(id:number)=>({app_instance_id:id,parent_document_id:fixture.root,base_revision:1n})),refreshUi:vi.fn(async()=>({windows:[target]})),acquireOwnedUiSurface:vi.fn((_id:number,value:unknown)=>value===target?lease:undefined) };
 const request={viewState:{},window:{key:"model",bodyKey:"scene"}};
 const run=(signal:AbortSignal,work:(lease:typeof lease)=>Promise<string>)=>withSavedWindowSurfaceV1({handle:handle as never,appId:"editor",instanceId:fixture.source,saved,signal},request as never,work as never);
 expect(await run(new AbortController().signal,async read=>{expect(read).toBe(lease);return "scene"})).toBe("scene");
 expect(handle.refreshUi.mock.calls[0][0]).toBe(fixture.detached); expect(handle.acquireOwnedUiSurface).toHaveBeenCalledWith(fixture.detached,target); expect(steps).toEqual(["close","destroy"]);
 current=true;steps.length=0; const controller=new AbortController();let finish!:(value:string)=>void;
 const pending=run(controller.signal,()=>new Promise(resolve=>{finish=resolve})); await vi.waitFor(()=>expect(finish).toBeDefined());controller.abort();finish("late");expect(await pending).toBeNull();expect(steps).toEqual(["close","destroy"]);
 current=true;steps.length=0;await expect(run(new AbortController().signal,async()=>{current=false;return "stale"})).resolves.toBeNull();expect(steps).toEqual(["close","destroy"]);
});


test("detached refresh refuses ambiguous windows and unhandled effects", async () => {
 const saved=encodeDocumentArchiveBytes({parent_pack:Uint8Array.from(fixture.pack),parent_spr:new Uint8Array(),members:[]});
 const target={key:"model",hash:"native:1"}; let response:unknown={windows:[target,target]};
 const handle={createApp:vi.fn(async()=>fixture.detached),destroyApp:vi.fn(async()=>{}),loadAppDocumentArchive:vi.fn(async()=>{}),readAppDocumentIdentity:vi.fn(async(id:number)=>({app_instance_id:id,parent_document_id:fixture.root,base_revision:1n})),refreshUi:vi.fn(async()=>response),acquireOwnedUiSurface:vi.fn()};
 const work=vi.fn(async()=>"scene");const run=()=>withSavedWindowSurfaceV1({handle:handle as never,appId:"editor",instanceId:fixture.source,saved,signal:new AbortController().signal},{viewState:{},window:{key:"model",bodyKey:"scene"}} as never,work);
 expect(await run()).toBeNull();expect(handle.acquireOwnedUiSurface).not.toHaveBeenCalled();
 response={windows:[target],requestedEffects:[{}]};await expect(run()).rejects.toThrow("thumbnail.window-effects");expect(handle.acquireOwnedUiSurface).not.toHaveBeenCalled();expect(work).not.toHaveBeenCalled();expect(handle.destroyApp).toHaveBeenCalledTimes(2);
});


test("detached world reads exact bounded records and refuses snapshot content",async()=>{
 let opens=0,closes=0,subscriptions=0,snapshotSource:number|null=null;const abort=new AbortController();
 const snapshots=new Map<number,unknown>([[1,{version:1,record:{id:1,children:[2],component:{type:"text"}}}],[2,{version:1,record:{id:2,children:[],component:{type:"surface",kind:"world-3d",docSchema:"world-3d@1"}},hasPreparedScene:true}]]);
 const source={view:{root:1,revision:1},subscribeNode:(id:number)=>{subscriptions++;return {snapshot:snapshots.get(id)}},unsubscribeNode:()=>{subscriptions--},openSceneRecord:()=>{opens++;let step=0;return {advance:()=>step++?{kind:"complete",items:0,bytes:0}:{kind:"value",items:1,bytes:64,value:{schema:"World3dScene",source:0,fields:[{name:"snapshot",type:"?#World3dSnapshotLease",source:snapshotSource,literal:null}]}},close:()=>{closes++;return true}}}};
 const lease={source,signal:abort.signal,current:()=>true};let calls=0;
 expect(await withDetachedWorldSceneV1(lease as never,abort.signal,async scene=>{calls++;expect(scene.schema).toBe("World3dScene");return "model"})).toBe("model");expect(subscriptions).toBe(0);expect(opens).toBe(closes);
 snapshotSource=4;expect(await withDetachedWorldSceneV1(lease as never,abort.signal,async()=>{calls++;return "wrong"})).toBeNull();expect(calls).toBe(1);expect(subscriptions).toBe(0);expect(opens).toBe(closes);
 snapshotSource=null;snapshots.set(1,{version:1,record:{id:1,children:[2,2],component:{type:"text"}}});expect(await withDetachedWorldSceneV1(lease as never,abort.signal,async()=>"wrong")).toBeNull();expect(subscriptions).toBe(0);
});


test("detached traversal reads an actual retained prepared World3d surface",async()=>{
 const {OwnedUiSurface}=await import("@semio-tech/ui-contract/retained/surface");const {OwnedUiOperation}=await import("@semio-tech/ui-contract/retained/operations");const {RetainedUiTypedCursor}=await import("@semio-tech/ui-contract/retained/wire/typed");const {encodePackValue}=await import("@semio-tech/framework/packs");
 const {loadRetainedWireFieldsFixture,loadRetainedTypedSceneFixture}=await import("@semio-tech/ui/testing/fixtures");const {DEFAULT_UI_DOCUMENT_LIMITS}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx");
 const fields=await loadRetainedWireFieldsFixture(), sceneFixture=await loadRetainedTypedSceneFixture(), world=sceneFixture.cases.find(row=>row.kind==="world-3d")!;const encodeText=(text:string)=>{const bytes=Buffer.from(text);if(bytes.length>=128)throw Error("fixture text");return Buffer.concat([Buffer.from([6,bytes.length]),bytes])};const entries=Object.entries(world.value);const vector={kind:world.kind,schema:world.schema,packet:Array.from(Buffer.concat([Buffer.from([13,entries.length]),...entries.flatMap(([key,value])=>[encodeText(key),encodeText(String(value))])]))};
 const grant={maxItems:1,maxBytes:4096},finish=(cursor:{advance(g:typeof grant):{kind:string}})=>{for(let i=0;i<100000;i++){const step=cursor.advance(grant);if(step.kind==="ready")return; if(step.kind==="rejected")throw Error("rejected");}throw Error("budget")};
 const retire=(cursor:{advance(g:typeof grant):{kind:string}})=>{for(let i=0;i<100000;i++){const step=cursor.advance(grant);if(step.kind==="complete")return;if(step.kind==="rejected"||step.kind==="blocked")throw Error("retire");}throw Error("budget")};
 const close=(cursor:{beginClose():void;closeStep(g:typeof grant):{kind:string}})=>{cursor.beginClose();for(let i=0;i<100000;i++){const step=cursor.closeStep(grant);if(step.kind==="complete")return;if(step.kind==="rejected"||step.kind==="blocked")throw Error("close");}throw Error("budget")};
 const surface=new OwnedUiSurface({actor:"scene",instance:7,surface:"window"},DEFAULT_UI_DOCUMENT_LIMITS,{usizeBits:64}); const typed=new RetainedUiTypedCursor(encodePackValue({...fields.node,children:[],component:{type:"surface",kind:vector!.kind,docSchema:vector!.schema,doc:{bytes:vector!.packet},bindings:[]}}),"node");finish(typed);const payload=typed.takeResult()!;close(typed);
 const patch=surface.beginPatch(0,1);patch.pushOperation(OwnedUiOperation.upsert(payload));retire(payload.beginClose());finish(patch);patch.pushOperation(OwnedUiOperation.setRoot(fields.node.id));finish(patch);patch.finishInput();finish(patch);patch.takeAcknowledgement();close(patch);
 expect(surface.view.root).toBe(fields.node.id);let opened=0;const source={get view(){return surface.view},subscribeNode:(id:number,notify:()=>void)=>{const read=surface.subscribeNode(id,notify);while(surface.maintenancePending)surface.advanceMaintenance(grant);expect(read.snapshot?.record?.component).toMatchObject({type:"surface",kind:"world-3d"});expect(read.snapshot?.sceneDiagnostic).toBeNull();expect(read.snapshot?.hasPreparedScene).toBe(true);return read},unsubscribeNode:(read:never)=>surface.unsubscribeNode(read),openSceneRecord:(...args:Parameters<typeof surface.openSceneRecord>)=>{opened++;return surface.openSceneRecord(...args)},openSceneText:(...args:Parameters<typeof surface.openSceneText>)=>surface.openSceneText(...args)};
 const controller=new AbortController(), order:string[]=[],target={key:"model",hash:"native"};let called=0;const saved=encodeDocumentArchiveBytes({parent_pack:Uint8Array.from(fixture.pack),parent_spr:new Uint8Array(),members:[]});const handle={createApp:async()=>fixture.detached,destroyApp:async()=>{order.push("destroy")},loadAppDocumentArchive:async()=>{},readAppDocumentIdentity:async(id:number)=>({app_instance_id:id,parent_document_id:fixture.root,base_revision:1n}),refreshUi:async()=>({windows:[target]}),acquireOwnedUiSurface:(id:number,section:unknown)=>{expect(id).toBe(fixture.detached);expect(section).toBe(target);return {source,signal:controller.signal,current:()=>true,close:async()=>{order.push("lease")}}}};const result=await withSavedWorldSceneV1({handle:handle as never,appId:"editor",instanceId:fixture.source,saved,signal:controller.signal},{viewState:{},window:{key:"model"}} as never,async scene=>{called++;expect(scene.schema).toBe("World3dScene");const meshes=scene.fields.find(field=>field.name==="meshesJson");expect(meshes?.source).not.toBeNull();expect(JSON.parse((await scene.readText(meshes!.source!))!)).toEqual([]);return "world"});
 expect(opened).toBe(1);expect(result).toBe("world");expect(called).toBe(1);expect(order).toEqual(["lease","destroy"]);while(surface.maintenancePending)surface.advanceMaintenance(grant);close(surface);
});


test("cancellation while advancing a retained scene retires reader and subscription",async()=>{
 const controller=new AbortController();let closed=0,unsubscribed=0;const snapshot={version:1,record:{id:1,children:[],component:{type:"surface",kind:"world-3d",docSchema:"world-3d@1"}},hasPreparedScene:true};
 const source={view:{root:1,revision:1},subscribeNode:()=>({snapshot}),unsubscribeNode:()=>{unsubscribed++},openSceneRecord:()=>({advance:()=>{controller.abort();return {kind:"pending",items:1,bytes:64}},close:()=>{closed++;return true}})};
 await expect(withDetachedWorldSceneV1({source,signal:controller.signal,current:()=>true} as never,controller.signal,async()=>"wrong")).rejects.toMatchObject({name:"AbortError"});expect(closed).toBe(1);expect(unsubscribed).toBe(1);
});


test("inline scene reconstructs complete exact carriers and rejects changed pages",async()=>{
 expect(new Ajv().validate({type:"object",required:["meshes","instances"],properties:{meshes:{type:"array"},instances:{type:"array"}},additionalProperties:false},inlineFixture)).toBe(true);
 const size=(n:number)=>{const a:number[]=[];do{const b=n&127;n=Math.floor(n/128);a.push(b|(n?128:0))}while(n);return a};
 const encode=(v:unknown):Buffer=>{if(typeof v==="string"){const b=Buffer.from(v);return Buffer.concat([Buffer.from([6,...size(b.length)]),b])}if(typeof v==="number"){const b=Buffer.alloc(9);b[0]=5;b.writeDoubleLE(v,1);return b}if(Array.isArray(v))return Buffer.concat([Buffer.from([10,...size(v.length)]),...v.map(encode)]);if(v&&typeof v==="object"){const e=Object.entries(v);return Buffer.concat([Buffer.from([13,...size(e.length)]),...e.flatMap(([k,x])=>[encode(k),encode(x)])])}throw Error("fixture")};
 const digest=(text:string)=>{let h=0xcbf29ce484222325n;for(const byte of Buffer.from(text))h=BigInt.asUintN(64,(h^BigInt(byte))*0x100000001b3n);return h.toString(16).padStart(16,"0")};
 const meshes=JSON.stringify(inlineFixture.meshes),instances=JSON.stringify(inlineFixture.instances);const spine={cameraJson:"{}",meshesJson:"",instancesJson:"",selectionJson:"",lanes:[{lane:"meshes",bytes:Buffer.byteLength(meshes),hash:digest(meshes)},{lane:"instances",bytes:Buffer.byteLength(instances),hash:digest(instances)}]};const packet=encode(spine);
 let damaged=false,closed=0;const text=(id:number,value:string)=>({version:1,record:{id,key:`leaf-${id}`,children:[],component:{type:"text",value:id===3&&damaged?value.replace("remodeling","zemodeling"):value}}});const carrier=(id:number,key:string,child:number)=>({version:1,record:{id,key,children:[child],component:{type:"container"}}});
 const snapshots=()=>new Map([[1,{version:1,record:{id:1,key:"model",children:[2,4],component:{type:"surface",kind:"world-3d",docSchema:"world-3d@1",doc:{bytes:{length:packet.length,byteAt:(n:number)=>packet[n]}}}},hasPreparedScene:true}], [2,carrier(2,"framework.scene.world3d.meshes",3)],[3,text(3,meshes)],[4,carrier(4,"framework.scene.world3d.instances",5)],[5,text(5,instances)]]);
 const source={view:{root:1,revision:1},subscribeNode:(id:number)=>({snapshot:snapshots().get(id)}),unsubscribeNode:()=>{},openSceneRecord:()=>{let step=0;return {advance:()=>step++?{kind:"complete",items:0,bytes:0}:{kind:"value",items:1,bytes:64,value:{schema:"World3dScene",source:0,fields:[{name:"snapshot",source:null}]}},close:()=>{closed++;return true}}}};const controller=new AbortController(),lease={source,signal:controller.signal,current:()=>true};
 const saved=encodeDocumentArchiveBytes({parent_pack:Uint8Array.from(fixture.pack),parent_spr:new Uint8Array(),members:[]}),target={key:"model",hash:"x"};let requested:unknown;const handle={createApp:async()=>fixture.detached,destroyApp:async()=>{},loadAppDocumentArchive:async()=>{},readAppDocumentIdentity:async(id:number)=>({app_instance_id:id,parent_document_id:fixture.root,base_revision:1n}),refreshUi:async(_id:number,input:unknown)=>{requested=input;return {windows:[target]}},acquireOwnedUiSurface:()=>({...lease,close:async()=>{}})};const run=()=>withSavedInlineWorldSceneV1({handle:handle as never,appId:"editor",instanceId:fixture.source,saved,signal:controller.signal},{viewState:{treeWindows:[{bodyKey:"wrong"}]},window:{key:"model",bodyKey:"scene",hash:"stale"}} as never,async scene=>scene);const scene=await run();expect(requested).toMatchObject({viewState:{treeWindows:[]},windows:[{key:"model",bodyKey:"scene"}]});expect((requested as {windows:Record<string,unknown>[]}).windows[0]).not.toHaveProperty("hash");expect(JSON.parse(scene!.meshesJson as string)[0].id).toBe("remodeling-result");expect(JSON.parse(scene!.instancesJson as string)).toEqual([]);damaged=true;expect(await run()).toBeNull();expect(closed).toBe(2);
});
