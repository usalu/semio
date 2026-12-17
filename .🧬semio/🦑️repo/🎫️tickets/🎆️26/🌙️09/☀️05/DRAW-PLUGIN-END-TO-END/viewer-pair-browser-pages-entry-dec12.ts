/** 🚚 Drive the actual React page receiver using controlled, native-shaped carriers. */
import { createElement, createRoot } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚛️react-port/🟦️.ts";
import { GuestDocumentWindowContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { TreeWindowContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts";
import { useSceneResourceTexts } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/⚛️receive/🟦️.ts";
import { findSceneLaneResources, SceneLaneResourceReader } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/📥️resources/🟦️.ts";
import { WINDOW_RESOURCE, windowResourceTextDigest } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🟦️.ts";
import { JsonLayersCanvasSession } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";

(window as any).probeMountedPages = async (input: any) => {
  const enc = new TextEncoder(), prefix = "framework.scene.canvas2d.", windowId = "window", surface = "scene", body = "body";
  const names = ["layers", "rasterSources"], lanes = names.map(lane => ({lane,bodyKey:prefix+lane}));
  const hash = (bytes: Uint8Array) => { let h=0xcbf29ce484222325n; for (const byte of bytes) h=BigInt.asUintN(64,(h^BigInt(byte))*0x100000001b3n); return h.toString(16).padStart(16,"0"); };
  const key = (lane: string, text: string) => {
    const owner=hash(enc.encode(`${windowId}\0${surface}/${prefix+lane}/0`)), digest=windowResourceTextDigest([text]), size=enc.encode(text).length;
    if (!size || size>WINDOW_RESOURCE.pageBytes) throw Error("fixture must fit one page");
    return `${WINDOW_RESOURCE.prefix}${owner}.${digest}.${size}`;
  };
  const old = input.old as string[], newer = input.new as string[];
  if(old[0]!==newer[0] || old[1]===newer[1]) throw Error("unexpected mounted generations");
  const refs = (pair: string[]) => names.map((lane,i)=>({lane,bytes:enc.encode(pair[i]!).length,hash:windowResourceTextDigest([pair[i]!])}));
  const record:any = {key:surface,children:[1,2],component:{type:"surface"}};
  let state:any, declared=refs(old), latest:any;
  const requests: Array<[string,number]> = [];
  const setFormPage = (resource: string, page: number) => requests.push([resource,page]);
  const store:any = {getState:()=>state};
  const host = (pair: string[], active: number, content?: string) => {
    const nodes = new Map<number,any>(); nodes.set(0,record);
    for(let i=0;i<2;i++){
      nodes.set(1+i,{key:prefix+names[i],children:[3+i],component:{type:"container"}});
      const children = i===active && content!==undefined ? [5+i] : [];
      nodes.set(3+i,{key:key(names[i]!,pair[i]!)+".1",children,component:{type:"container"}});
      if(children.length) nodes.set(5+i,{key:"c0",children:[],component:{type:"text",value:content}});
    }
    state={nodes};
  };
  const mount=document.createElement("div"); document.body.appendChild(mount); let root=createRoot(mount);
  const Probe=()=>{latest=useSceneResourceTexts(record,store,declared,lanes as any);return null;};
  const render=()=>root.render(createElement(GuestDocumentWindowContext.Provider,{value:windowId},createElement(TreeWindowContext.Provider,{value:{bodyKey:body,openStates:{},setOpen:()=>{},reportWindows:()=>{},setFormPage} as any},createElement(Probe))));
  const wait=async (check:()=>boolean,label:string)=>{for(let i=0;i<200;i++){if(check())return;await new Promise(r=>setTimeout(r,10));}throw Error(`timeout ${label}: ${JSON.stringify(requests)}`);};
  host(old,0,old[0]); render();
  const oldKey=key(names[1]!,old[1]!); await wait(()=>requests.some(([k,v])=>k===oldKey&&v===1),"old source request");
  host(old,1,old[1]); render(); await wait(()=>latest?.texts.size===2,"old pair");
  const first=[latest.texts.get(prefix+names[0]),latest.texts.get(prefix+names[1])];
  if(first[0]!==old[0]||first[1]!==old[1]) throw Error("old bytes changed");
  declared=refs(newer); host(newer,-1); render();
  const newKey=key(names[1]!,newer[1]!); await wait(()=>requests.some(([k,v])=>k===newKey&&v===1),"new source request");
  if(latest.texts.get(prefix+names[1])===old[1]) throw Error("stale source published");
  const plans=findSceneLaneResources(record,state,declared,lanes as any,windowId);
  const plan=plans.find(p=>p.bodyKey===prefix+names[1])!;
  const staleState=(()=>{host(old,-1);const p=findSceneLaneResources(record,state,refs(old),lanes as any,windowId).find(x=>x.bodyKey===prefix+names[1])!;return p.segments[0]!.page;})();
  const reader=new SceneLaneResourceReader(plan);
  if(reader.accept(staleState,old[1]!)||reader.text!==undefined) throw Error("stale resource accepted");
  host(newer,-1); root.unmount();
  await wait(()=>requests.some(([k,v])=>k===newKey&&v===0),"cancel request");
  root=createRoot(mount); host(newer,0,newer[0]); render();
  await wait(()=>requests.filter(([k,v])=>k===newKey&&v===1).length>=2,"new request after remount");
  host(newer,1,newer[1]); render(); await wait(()=>latest?.texts.size===2,"new pair");
  const final=[latest.texts.get(prefix+names[0]),latest.texts.get(prefix+names[1])];
  if(final[0]!==newer[0]||final[1]!==newer[1]) throw Error("new bytes changed");
  let layerText=first[0],sourceText=first[1];
  const canvas=document.createElement("canvas");canvas.width=canvas.height=64;document.body.appendChild(canvas);
  const session=new JsonLayersCanvasSession(()=>layerText,{x:0,y:0,zoom:1},()=>{},undefined,undefined,undefined,undefined,()=>sourceText);
  await session.attachCanvas(canvas,64,64,1);const pixel=()=>Array.from(canvas.getContext("2d")!.getImageData(39,40,1,1).data);const before=pixel();
  layerText=final[0];sourceText=final[1];session.syncLayersJson();await (session as any).preloadImages();session.renderFrame();const after=pixel();
  root.unmount();
  return {before,after,oldRequest:oldKey,newRequest:newKey,cancelled:requests.some(([k,v])=>k===newKey&&v===0),staleRejected:true,requests:requests.length};
};
