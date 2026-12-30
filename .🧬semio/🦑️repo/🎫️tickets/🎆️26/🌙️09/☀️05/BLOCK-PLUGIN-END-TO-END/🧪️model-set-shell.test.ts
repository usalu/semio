import { expect,test,mock } from "bun:test";
import { readFileSync } from "node:fs";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
const base="../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";
const plumbing=base+"🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
const effectDispatch=base+"🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
const actual=await import(plumbing);let files:File[]=[];const selections:any[]=[];const sent:any[]=[];
mock.module(plumbing,()=>({...actual,requestFileSelectionV1:async(...args:any[])=>{selections.push(args);return files},fileChooserAllowedV1:()=>true}));
mock.module(effectDispatch,()=>({makeEffectDispatchOne:()=>async(action:string,args:unknown)=>sent.push([action,args]),ownedEffectInvocationV1:()=>{}}));
const {applyRequestFileOpenEffect}=await import(base+"🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts");
const fixture=JSON.parse(readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set.json","utf8"));
const handle:any={pluginId:"p",subscribeOperationCompletions:()=>()=>{},subscribeOperationTerminals:()=>()=>{}};
const session:any={pluginId:"p",instanceId:1,app:{id:"a",actions:[],windowKinds:[],commands:[{id:"importMesh",args:[{id:"fileReferenceAbove",schema:{max:193512}},{id:"fileModelAsGlb",presentation:{kind:"hidden"}},{id:"fileModelSetAsGlb",presentation:{kind:"hidden"}}]}]},viewState:{windowId:"w"}};
const owner:any={inputSeq:3,plugin:handle,session};const core:any={openDocumentSessionsRef:{current:new Map()},sessionWorkRef:{current:{begin:()=>()=>{}}},documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:new AbortController().signal,progress:()=>{},finish:()=>{}}),notifyDocumentTransfer:()=>{}}}};
const open=()=>applyRequestFileOpenEffect({originWindow:null,loadedPlugins:[{handle}],isCurrentEffectOwner:()=>true,resolvedTargetViewState:()=>session.viewState,effect:{requestFileOpen:{accept:".glb,.gltf,.obj,.stl,.ply",readAs:"dataUrl",importAction:"importMesh",multiple:false,maxFileBytes:64*1024*1024}},baseSession:session,core,applyDeferredResponse:async()=>{},effectOwner:owner} as never);
test("single-file effect uses declared browser file-set chooser and produces one GLB",async()=>{
 files=[new File([JSON.stringify(fixture.document)],"model.gltf"),new File([new Uint8Array(fixture.resources[0].bytes)],fixture.resources[0].path)];
 await open();
 expect(selections).toEqual([[".glb,.gltf,.obj,.stl,.ply,.bin,.png,.jpg,.jpeg",true]]);expect(sent).toHaveLength(1);expect(sent[0][0]).toBe("importMesh");
 const value=sent[0][1] as {name:string;payload:string};expect(value.name).toBe("model.gltf");
 const parsed=await new GLTFLoader().parseAsync(Uint8Array.from(Buffer.from(value.payload.split(",")[1]!,"base64")).buffer,"");
 const mesh:any=parsed.scene.children[0];expect(Array.from(mesh.geometry.attributes.position.array)).toEqual(fixture.positions);
});

test("standalone selection remains one import and missing resources are refused",async()=>{
 selections.length=0;sent.length=0;
 files=[new File(["v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n"],"one.obj")];await open();expect(sent).toHaveLength(1);expect(sent[0][1].name).toBe("one.obj");
 sent.length=0;files=[new File([JSON.stringify(fixture.document)],"model.gltf"),new File(["x"],"wrong.bin")];await open();expect(sent).toHaveLength(1);expect(sent[0][1].payload).toStartWith("semio-refused:");
 sent.length=0;files=[new File([JSON.stringify(fixture.document)],"model.gltf"),new File([new Uint8Array(fixture.resources[0].bytes)],fixture.resources[0].path),new File(["x"],fixture.resources[0].path)];await open();expect(sent).toHaveLength(1);expect(sent[0][1].payload).toStartWith("semio-refused:");
});
test("without the exact declaration the authored single chooser remains",async()=>{
 selections.length=0;sent.length=0;const commands=session.app.commands;session.app.commands=[{id:"importMesh",args:commands[0].args.filter((x:any)=>x.id!=="fileModelSetAsGlb")}];
 try{files=[new File(["v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n"],"one.obj")];await open();expect(selections).toEqual([[".glb,.gltf,.obj,.stl,.ply",false]]);expect(sent).toHaveLength(1)}finally{session.app.commands=commands}
});
