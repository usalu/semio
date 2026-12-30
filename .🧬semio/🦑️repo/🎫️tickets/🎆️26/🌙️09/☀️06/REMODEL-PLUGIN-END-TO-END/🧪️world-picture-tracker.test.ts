import {expect,test,vi} from "vitest";
import {PNG} from "pngjs";
const ports=vi.hoisted(()=>({world:vi.fn(),paint:vi.fn()}));
vi.mock("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🖼️thumbnail/🌐️browser/saved-world.ts",()=>({withSavedInlineWorldSceneV1:ports.world}));
vi.mock("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🖼️thumbnail/🎨️paint/🟦️.ts",()=>({paintPictureV1:ports.paint}));
import {createDocumentPictureTrackerV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🖼️thumbnail/🌐️browser/🟦️.ts";

test("a 3D picture uses exact saved bytes and commits under their saved head",async()=>{
 vi.useFakeTimers();try{
 const raw=PNG.sync.write(new PNG({width:2,height:1})),head={revision:3,sha256:"saved",bytes:3},saved=Uint8Array.from([1,2,3]);expect(PNG.sync.read(raw).width).toBe(2);
 const candidate={cameraJson:"{}",selectionJson:"{}",meshesJson:JSON.stringify([{id:"mesh",data:{positions:[0,0,0,1,0,0,0,1,0],indices:[0,1,2]}}]),instancesJson:JSON.stringify([{meshId:"mesh"}])};
 ports.world.mockImplementation(async(_request,_window,use)=>use(candidate));ports.paint.mockResolvedValue(new Uint8Array(raw));const capture=vi.fn(async()=>new Uint8Array(raw));const world={environment:()=>({locale:"de",terminology:"native"}),capture,subscribe:vi.fn()};
 let changed:(notice:{id:string;revision:number})=>void=()=>{};const keep=vi.fn(async()=>true),store={savedSnapshot:vi.fn(async()=>({head,bytes:saved})),unpicturedRevision:vi.fn(async()=>3),setThumbnailForHead:keep,subscribe:vi.fn((listener)=>{changed=listener})};
 const tracker=createDocumentPictureTrackerV1({snapshot:()=>({activeId:"entry"})},async()=>store as never,world as never);
 tracker("entry",{instanceId:7,app:{id:"editor",io:{ports:[]},windowKinds:[{id:"model",bodyKey:"body",surfaceKind:"world-3d"}]} as never,handle:{loadAppDocumentArchive:vi.fn()} as never});
 await vi.advanceTimersByTimeAsync(50000);expect(ports.world).toHaveBeenCalledOnce();expect(ports.world.mock.calls[0]![0].saved).toBe(saved);expect(ports.world.mock.calls[0]![1].viewState.locale).toBe("de");expect(capture).toHaveBeenCalledOnce();expect(keep).toHaveBeenCalledOnce();expect(keep.mock.calls[0]![0]).toBe("entry");expect(keep.mock.calls[0]![1]).toBe(head);expect(PNG.sync.read(Buffer.from(keep.mock.calls[0]![2])).width).toBe(2);changed({id:"entry",revision:3});await vi.advanceTimersByTimeAsync(50000);expect(capture).toHaveBeenCalledOnce();expect(keep).toHaveBeenCalledOnce();
 }finally{vi.useRealTimers();ports.world.mockReset();ports.paint.mockReset();}
});

test("a renderer that mounts after the first save retries the unpictured head",async()=>{
 vi.useFakeTimers();try{
 const raw=PNG.sync.write(new PNG({width:2,height:1})),head={revision:3},saved=new Uint8Array([1]);let environment:{locale:string;terminology:string}|null=null,changed=()=>{};
 const scene={cameraJson:"{}",selectionJson:"{}",meshesJson:JSON.stringify([{id:"mesh",data:{positions:[0,0,0,1,0,0,0,1,0],indices:[0,1,2]}}]),instancesJson:JSON.stringify([{meshId:"mesh"}])};ports.world.mockImplementation(async(_request,_window,use)=>use(scene));ports.paint.mockResolvedValue(new Uint8Array(raw));
 const keep=vi.fn(async()=>true),store={savedSnapshot:vi.fn(async()=>({head,bytes:saved})),unpicturedRevision:vi.fn(async()=>3),setThumbnailForHead:keep,subscribe:vi.fn()},world={environment:()=>environment,capture:async()=>new Uint8Array(raw),subscribe:(listener:()=>void)=>{changed=listener;return ()=>{}}};
 const tracker=createDocumentPictureTrackerV1({snapshot:()=>({activeId:"entry"})},async()=>store as never,world as never);tracker("entry",{instanceId:7,app:{id:"editor",io:{ports:[]},windowKinds:[{id:"model",bodyKey:"body",surfaceKind:"world-3d"}]} as never,handle:{loadAppDocumentArchive:vi.fn()} as never});
 await vi.advanceTimersByTimeAsync(50000);expect(keep).not.toHaveBeenCalled();environment={locale:"en",terminology:"native"};changed();await vi.advanceTimersByTimeAsync(50000);expect(keep).toHaveBeenCalledOnce();expect(keep.mock.calls[0]![1]).toBe(head);
 }finally{vi.useRealTimers();ports.world.mockReset();ports.paint.mockReset();}
});

test("a second tracker skips a thumbnail already tied to the exact real BrowserStore head",async()=>{
 const {webcrypto,createHash}=await import("node:crypto"),{createBrowserStoreV1,memoryRecordStoreV1}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts");vi.stubGlobal("crypto",webcrypto);vi.useFakeTimers();
 try{
 const saved=new Uint8Array([5,6,7]),store=await createBrowserStoreV1(memoryRecordStoreV1());expect((await store.write("entry",saved,null)).ok).toBe(true);const head=(await store.savedSnapshot("entry"))!.head;expect(head.sha256).toBe(createHash("sha256").update(saved).digest("hex"));
 const raw=PNG.sync.write(new PNG({width:2,height:1})),scene={cameraJson:"{}",selectionJson:"{}",meshesJson:JSON.stringify([{id:"mesh",data:{positions:[0,0,0,1,0,0,0,1,0],indices:[0,1,2]}}]),instancesJson:JSON.stringify([{id:"one",meshId:"mesh"}])};ports.world.mockImplementation(async(_request,_window,use)=>use(scene));ports.paint.mockResolvedValue(new Uint8Array(raw));const capture=vi.fn(async()=>new Uint8Array(raw));const world={environment:()=>({locale:"en",terminology:"native"}),capture,subscribe:()=>()=>{}};
 expect(await store.unpicturedRevision("entry")).toBe(head.revision);expect(await store.savedSnapshot("entry",{unpictured:true})).not.toBeNull();
 const kept=vi.fn(store.setThumbnailForHead),observed={...store,setThumbnailForHead:kept};
 const program={instanceId:7,app:{id:"editor",io:{ports:[]},windowKinds:[{id:"model",bodyKey:"body",surfaceKind:"world-3d"}]} as never,handle:{loadAppDocumentArchive:vi.fn()} as never}, make=()=>createDocumentPictureTrackerV1({snapshot:()=>({activeId:"entry"})},async()=>observed,world as never);
 make()("entry",program);await vi.advanceTimersByTimeAsync(50000);vi.useRealTimers();await vi.waitFor(()=>expect(kept).toHaveBeenCalledOnce(),{timeout:2000,interval:10});expect(await kept.mock.results[0]!.value).toBe(true);expect(capture).toHaveBeenCalledOnce();expect(PNG.sync.read(Buffer.from((await store.thumbnailForArchive("entry",saved))!)).width).toBe(2);vi.useFakeTimers();make()("entry",program);await vi.advanceTimersByTimeAsync(50000);expect(capture).toHaveBeenCalledOnce();
 }finally{vi.useRealTimers();vi.unstubAllGlobals();ports.world.mockReset();ports.paint.mockReset();}
});
