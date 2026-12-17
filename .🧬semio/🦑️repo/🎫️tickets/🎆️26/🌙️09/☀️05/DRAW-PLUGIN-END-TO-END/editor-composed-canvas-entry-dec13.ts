import { Canvas2dHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx";
/** 🖼️ Exercise the real retained SurfaceView with controlled resource page arrivals. */
import { createElement, createRoot } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚛️react-port/🟦️.ts";
import { UiDocumentStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx";
import { GuestDocumentWindowContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { TreeWindowContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts";
import { SurfaceView } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖼️surface-views/🟦️.tsx";
import { registerComponentSceneHostV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🗺️element-host-registry/🟦️.ts";
import { WINDOW_RESOURCE, windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";

export function scenePacket(spine: unknown): number[] {
  const out: number[] = [];
  const textEncoder = new TextEncoder();
  const length = (value: number) => {
    while (value > 127) { out.push((value & 127) | 128); value >>>= 7; }
    out.push(value);
  };
  const emit = (value: unknown) => {
    if (typeof value === "number" && Number.isSafeInteger(value) && value >= 0) { out.push(3); length(value); }
    else if (typeof value === "string") {
      const bytes = textEncoder.encode(value); out.push(6); length(bytes.length); out.push(...bytes);
    } else if (Array.isArray(value)) {
      out.push(10); length(value.length); for (const item of value) emit(item);
    } else if (value !== null && typeof value === "object") {
      const entries = Object.entries(value); out.push(13); length(entries.length);
      for (const [key, item] of entries) { emit(key); emit(item); }
    } else throw Error("unsupported fixture scene value");
  };
  emit(spine);
  return out;
}

(window as any).probeComposedSurface = async (input: any) => {
  const bytes = new TextEncoder(), prefix = "framework.scene.canvas2d.";
  const windowId = "window", surfaceKey = "scene", body = "body";
  const pairNames = ["layers", "rasterSources"];
  const stable = input.raw.old[0];
  const baseHash = windowResourceTextDigest([stable]);
  const firstSource = input.raw.old[1], secondSource = input.raw.new[1];
  if (stable !== input.raw.new[0] || firstSource === secondSource) throw Error("fixture requires same model and changed raster");
  const valid = {...input.frame, baseHash, leading:[{id:"meta:utility",role:"meta",utility:"editNodes"},{id:"Grün"}], patches:[], trailing:[]};
  const firstFrame = JSON.stringify(valid);
  const updatedFrame = JSON.stringify({...valid, leading:[{id:"Änderung"}],
    patches:[{id:"a",transform:[2,0,1,3,13,7]}]});
  const ordinaryOverlay = JSON.stringify([{id:"ordinary"}]);
  const wrongBase = JSON.stringify({...valid,baseHash:"0000000000000000"});
  const forged = {...valid,leading:[{id:"forged"}]};
  const requests: Array<[string, number]> = [];
  const store = new UiDocumentStore(1 as any);
  const rootNode = document.createElement("div");
  rootNode.style.cssText="width:64px;height:64px";
  const style = document.createElement("style");
  style.textContent=".semio-canvas-2d-host,.semio-canvas-2d-host > div,.semio-canvas-2d-host canvas {width:64px!important;height:64px!important;display:block}";
  document.head.appendChild(style);
  document.body.appendChild(rootNode);
  const root = createRoot(rootNode);
  const setFormPage = (resource: string, page: number) => requests.push([resource, page]);
  const treeContext = { bodyKey:body,openStates:{},setOpen(){},reportWindows(){},setFormPage };
  const calls: any[] = [];
  const interp = {store, onAction:(action: any)=>{calls.push(action);}};
  const retire = registerComponentSceneHostV1("canvas-2d", () => (props: any) => {
    const scene = props.node.canvas2d;
    return createElement("div", {},
      createElement("output", {id:"host",style:{display:"none"}}, JSON.stringify({revision:scene.probeRevision,layers:scene.layersJson,sources:scene.rasterSourcesJson,frame:scene.canvasFrame ?? null})),
      createElement(Canvas2dHost, props));
  });
  const put = (source:string, active:number, overlay: string|null, options:{badLength?:boolean; duplicate?:boolean; recordId?:number}={}) => {
    const pair = [stable, source];
    const refs = pairNames.map((lane,index)=>({lane, bytes:bytes.encode(pair[index]!).length,hash:windowResourceTextDigest([pair[index]!])}));
    const nodes:any[]=[];
    const record = (id:number,key:string,children:number[],component:any) => ({id,key,children,component,disabled:false,accessibility:{},bindings:[]});
    const addOverlay = (id:number,payload:string) => {
      const expected=bytes.encode(payload).length;
      nodes.push(record(id,prefix+"overlayLayers",[id+1],{type:"container"}));
      nodes.push(record(id+1,"c0",[],{type:"text",value:String(expected+Number(options.badLength===true))+"\n"+payload}));
    };
    const children=[2,3];
    for(let i=0;i<2;i++) {
      const text=pair[i]!, lane=pairNames[i]!, ref=refs[i]!, rootId=2+i, pageId=4+i, leafId=6+i;
      const owner=windowResourceTextDigest([`${windowId}\0${surfaceKey}/${prefix+lane}/0`]);
      const request=`${WINDOW_RESOURCE.prefix}${owner}.${ref.hash}.${ref.bytes}`;
      nodes.push(record(rootId,prefix+lane,[pageId],{type:"container"}));
      nodes.push(record(pageId,request+".1",active===i?[leafId]:[],{type:"container"}));
      if(active===i)nodes.push(record(leafId,"c0",[],{type:"text",value:text}));
    }
    if(overlay!==null){ children.push(8);addOverlay(8,overlay); }
    if(options.duplicate && overlay!==null){ children.push(10);addOverlay(10,overlay); }
    const spine={cameraX:0,cameraY:0,zoom:1,probeRevision:revision+1,layersJson:"[]",lanes:refs,canvasFrame:forged};
    const recordId=options.recordId ?? 1;
    const surface=record(recordId,surfaceKey,children,{type:"surface",kind:"canvas-2d",docSchema:"canvas-2d@1",doc:{bytes:scenePacket(spine)}});
    nodes.push(surface);
    store.loadSnapshot({surface:1,root:recordId,layoutEpoch:0n,revision:++revision,nodes} as any);
    root.render(createElement(GuestDocumentWindowContext.Provider,{value:windowId},
      createElement(TreeWindowContext.Provider,{value:treeContext as any},createElement(SurfaceView,{record:surface,context:interp} as any))));
  };
  let revision=0;
  const observed = () => {
    const output = rootNode.querySelector("#host");
    return output ? JSON.parse(output.textContent ?? "null") : undefined;
  };
  const wait = async (predicate:()=>boolean,label:string) => {
    for(let i=0;i<200;i++){if(predicate())return;await new Promise(r=>setTimeout(r,10));}
    throw Error(`timeout ${label}: ${JSON.stringify({requests,host:observed(),html:rootNode.innerHTML.slice(0,600)})}`);
  };
  const request = (source:string) => {
    const digest=windowResourceTextDigest([source]), size=bytes.encode(source).length;
    const owner=windowResourceTextDigest([`${windowId}\0${surfaceKey}/${prefix}rasterSources/0`]);
    return `${WINDOW_RESOURCE.prefix}${owner}.${digest}.${size}`;
  };
  const pixel = (x:number,y:number) => {
    const canvas = rootNode.querySelector("canvas");
    if (!canvas || canvas.width<64 || canvas.height<64) return [];
    return Array.from(canvas.getContext("2d")?.getImageData(x,y,1,1).data ?? []);
  };
  const rgba = (r:number,g:number,b:number) => JSON.stringify([r,g,b,255]);
  try {
    put(firstSource,0,firstFrame);
    await wait(()=>requests.some(([key,page])=>key===request(firstSource)&&page===1),"initial source request");
    if (observed()?.frame) throw Error("frame passed before paired sources");
    put(firstSource,1,firstFrame);
    await wait(()=>observed()?.frame?.overlayText===firstFrame,"valid UTF-8 frame");
    if (observed().layers!==stable || observed().sources!==firstSource) throw Error("host bytes changed");
    await wait(()=>JSON.stringify(pixel(39,40))===rgba(255,0,0),"visible first raster");
    put(firstSource,-1,updatedFrame);
    await wait(()=>observed()?.frame?.overlayText===updatedFrame,"carrier-only update");
    await wait(()=>JSON.stringify(pixel(47,40))===rgba(255,0,0) && JSON.stringify(pixel(39,40))!==rgba(255,0,0),"visible affine patch");
    put(firstSource,-1,ordinaryOverlay);
    await wait(()=>observed()?.frame?.overlayText===ordinaryOverlay,"ordinary overlay");
    if (observed().layers!==stable) throw Error("overlay duplicated into base");
    put(firstSource,-1,wrongBase);await wait(()=>observed()?.revision===revision && observed()?.frame===null,"wrong digest");
    put(firstSource,-1,firstFrame,{badLength:true});await wait(()=>observed()?.revision===revision && observed()?.frame===null,"malformed length");
    put(firstSource,-1,firstFrame,{duplicate:true});await wait(()=>observed()?.revision===revision && observed()?.frame===null,"duplicate carrier");
    put(firstSource,-1,null);await wait(()=>observed()?.revision===revision && observed()?.frame===null,"forged spine field");
    put(secondSource,-1,firstFrame);
    await wait(()=>requests.some(([key,page])=>key===request(secondSource)&&page===1),"replacement source request");
    if (observed()?.frame || observed()?.sources===firstSource) throw Error("stale frame or raster survived missing replacement");
    put(secondSource,1,firstFrame);
    await wait(()=>observed()?.frame?.overlayText===firstFrame && observed()?.sources===secondSource,"replacement pair published");
    const requestedBefore= requests.length;
    put(secondSource,-1,firstFrame,{recordId:21});
    await wait(()=>requests.length>requestedBefore,"new record request on identical resource");
    if (observed()?.frame) throw Error("old record proof crossed owner change");
    put(secondSource,0,firstFrame,{recordId:21});
    await wait(()=>requests.slice(requestedBefore).some(([key,page])=>key===request(secondSource)&&page===1),"new record source request");
    put(secondSource,1,firstFrame,{recordId:21});
    await wait(()=>observed()?.frame?.surfaceId===21 && observed()?.frame?.overlayText===firstFrame,"new record acquired both proofs");
    await wait(()=>JSON.stringify(pixel(39,40))===rgba(0,0,255),"visible replacement raster");
    const hasSparse=typeof input.raw.sparseFrame==="string";
    let sparseParses=0;
    let restoredPathCompiles=0;
    let editedPathCompiles=0;
    const [sampleX,sampleY]:readonly [number,number]=input.raw.pixel ?? [28,16];
    if(hasSparse) {
      const parse=JSON.parse;
      const NativePath2D=globalThis.Path2D;
      globalThis.Path2D=new Proxy(NativePath2D,{construct(target,args) {
        const path=args[0];
        if(typeof path==="string" && input.raw.commandReceiptSha256) {
          const values=path.trim().replaceAll(/\s+/gu," ");
          if(values==="M 0 0 C 10 20 30 20 40 0") restoredPathCompiles++;
          if(values==="M 0 0 C 20 30 30 20 40 0") editedPathCompiles++;
        }
        return Reflect.construct(target,args);
      }});
      JSON.parse=(value:string,reviver?:Parameters<typeof parse>[1]) => {
        if(value===input.raw.sparseFrame) sparseParses++;
        return parse(value,reviver);
      };
      try {
      await wait(()=>JSON.stringify(pixel(sampleX,sampleY))!==rgba(255,0,0),"sparse baseline");
      put(secondSource,-1,input.raw.sparseFrame,{recordId:21});
      await wait(()=>observed()?.frame?.overlayText===input.raw.sparseFrame && JSON.stringify(pixel(sampleX,sampleY))===rgba(255,0,0),"native sparse patch paints red extension");
      put(secondSource,-1,firstFrame,{recordId:21});
      await wait(()=>observed()?.frame?.overlayText===firstFrame && JSON.stringify(pixel(sampleX,sampleY))!==rgba(255,0,0),"sparse frame resets to baseline");
      } finally { JSON.parse=parse; globalThis.Path2D=NativePath2D; }
    }
    await new Promise<void>(complete => {
      (window as any).editorPointerProbe = { calls, complete };
    });
    return {cases:15+Number(hasSparse),sparseParses,restoredPathCompiles,editedPathCompiles,requests:requests.length,baseHash,recordId:observed().frame.surfaceId,rendererPixel:pixel(39,40),
      pointer: calls.filter(row => row.action.startsWith("canvasPointer")).map(row=>({name:row.action,cancelled:row.args.cancelled ?? false,world:[row.args.worldX,row.args.worldY]}))};
  } finally { root.unmount(); retire(); rootNode.remove(); style.remove(); }
};
