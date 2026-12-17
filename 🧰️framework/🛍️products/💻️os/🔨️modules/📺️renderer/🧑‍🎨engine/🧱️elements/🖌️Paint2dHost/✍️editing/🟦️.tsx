import { parsePixelLayerSelectionV1 } from "@semio-tech/framework/pixels/selection";
import { maskCoverage } from "../../../../../../../../🔨️modules/🔲️pixels/🧩️compositing/🗂️layers/🟦️.ts";
/** 🧰️ Accessible pixel tools over the authoritative paint scene and command channel. */
import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent, type WheelEvent, type RefObject } from "../../⚛️react-port/🟦️.ts";
import { GestureRecognizer, type ActionDispatchLifecycleV1 } from "@semio-tech/framework";
import { canvasPinchCamera, type CanvasCamera } from "../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import { useTranslation, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import { validateExtent, type PixelImage, type PixelPoint, type SelectionMerge } from "@semio-tech/framework/pixels/editing";
import { STROKE_POINT_CAP, cursorAnnouncement, keyboardCameraStep, keyboardMarquee, keyboardStampPath, rolloverStroke, stepKeyboardCursor, strokeLimitState, type PixelCursor } from "./⌨️keyboard/🟦️.ts";
import { layerPoint, pixelLayers, maskLayers, pixelGestureRevision, restoreSelection, type PixelLayer } from "./🟦️.ts";
import {preparePixelSourceBytes,prepareBlankPixelSource,pixelReadbackView} from "./📥️source/🟦️.ts";

const labels = {
  en: {
    imageEditor: "Image editor",
    keyboard: "Arrows move the pixel cursor. Shift and arrows extend a selection. Enter or Space paints, fills or selects. Plus, minus and 0 zoom. Middle mouse or Space pans. Escape cancels the current gesture or preparation.",
    busy: "Preparing edit",
    submitted: "Edit submitted",
    applied: "Edit applied",
    cancelled: "Edit cancelled",
    taskTitle: "Image edit",
    pending: "Editing image; progress and cancellation are available in Tasks.",
    refused: "The edit could not be applied. Try again on the current image.",
    superseded: "A newer action replaced this edit.",
    error: "Image edit failed",
    strokeNearing: "This stroke is nearing its segment length; painting continues in segments within one undo step",
    strokeLimit: "Selection path limit reached; release to apply",
    noLayer: "Select a pixel layer to edit",
  },
  de: {
    imageEditor: "Bildeditor",
    keyboard: "Pfeiltasten bewegen den Pixelcursor. Umschalt und Pfeiltasten erweitern die Auswahl. Eingabe oder Leertaste malt, füllt oder wählt aus. Plus, Minus und 0 zoomen. Mittlere Maustaste oder Leertaste verschiebt die Ansicht. Escape bricht die aktuelle Geste oder Vorbereitung ab.",
    busy: "Bearbeitung vorbereiten",
    submitted: "Bearbeitung übermittelt",
    applied: "Bearbeitung angewendet",
    cancelled: "Bearbeitung abgebrochen",
    taskTitle: "Bildbearbeitung",
    pending: "Bild wird bearbeitet; Fortschritt und Abbruch sind unter Aufgaben verfügbar.",
    refused: "Die Bearbeitung konnte nicht angewendet werden. Auf dem aktuellen Bild erneut versuchen.",
    superseded: "Eine neuere Aktion hat diese Bearbeitung ersetzt.",
    error: "Bildbearbeitung fehlgeschlagen",
    strokeNearing: "Dieser Strich erreicht bald seine Segmentlänge; das Malen läuft in Segmenten innerhalb eines Rückgängig-Schritts weiter",
    strokeLimit: "Pfadgrenze der Auswahl erreicht; zum Anwenden loslassen",
    noLayer: "Eine Pixelebene zum Bearbeiten auswählen",
  },
} as const;
type Tool = "layers"|"hand"|"brush"|"eraser"|"rectangle"|"ellipse"|"lasso"|"wand"|"bucket"|"eyedropper";
const surfaceTools = new Map<string, Tool>([
  ["panCanvas", "hand"],
  ["paintBrush", "brush"],
  ["paintEraser", "eraser"],
  ["selectMarquee", "rectangle"],
  ["selectEllipse", "ellipse"],
  ["selectLasso", "lasso"],
  ["selectWand", "wand"],
  ["paintBucket", "bucket"],
  ["sampleColor", "eyedropper"],
]);
/** 🌊️ How many new samples a stroke gathers before it streams them as one `paintStroke{phase:"stream"}` tick — the wgpu
 * host's `RASTER_STROKE_STREAM_BATCH` (`🗺️surface/🎨️paint/✍️gesture`). */
const STROKE_STREAM_BATCH=16;
let strokePress=0;

async function decodeLayer(layer:PixelLayer,assetsJson:string,signal:AbortSignal,onProgress:(fraction:number)=>void):Promise<PixelImage> {
  validateExtent(layer.width,layer.height);
  if(signal.aborted) throw new DOMException("Cancelled","AbortError");
  if(!layer.imageKey) return prepareBlankPixelSource(layer.width,layer.height,layer.target,{signal,onProgress});
  const assets=JSON.parse(assetsJson) as Record<string,{mime:string;data:string}>;
  const asset=assets[layer.imageKey];
  if(!asset) throw new Error("Layer image is unavailable");
  const bytes=await preparePixelSourceBytes(asset.data,{signal,onProgress});
  const bitmap=await createImageBitmap(new Blob([bytes],{type:asset.mime}));
  try {
    if(signal.aborted) throw new DOMException("Cancelled","AbortError");
    validateExtent(bitmap.width,bitmap.height);
    const canvas=document.createElement("canvas");canvas.width=bitmap.width;canvas.height=bitmap.height;
    const context=canvas.getContext("2d",{willReadFrequently:true});
    if(!context) throw new Error("Pixel canvas is unavailable");
    context.drawImage(bitmap,0,0);
    const pixels=pixelReadbackView(context.getImageData(0,0,bitmap.width,bitmap.height).data);
    return {width:bitmap.width,height:bitmap.height,pixels};
  } finally { bitmap.close(); }
}

export function PixelEditingOverlay({documentJson,assetsJson,assetExtentsJson,selectionJson,pixelSelectionJson,activeUtility,readUtility,readTool,brushSize,brushOpacity,brushColor,paintTarget:target,maskValue,selectionMerge:merge="replace",camera,container,dispatch,onWheel,onCameraChange}:{
  documentJson:string;assetsJson:string;assetExtentsJson:string;selectionJson:string;pixelSelectionJson?:string;activeUtility:string;readUtility?:()=>Readonly<{value:string|null;generation:number;revision?:number;pending?:boolean}>;readTool?:()=>Readonly<{value:string|null;generation:number;revision?:number;pending?:boolean}>;brushSize:number;brushOpacity:number;brushColor:string;paintTarget:"pixels"|"mask";maskValue:number;
  selectionMerge?:SelectionMerge;camera:RefObject<{x:number;y:number;zoom:number}>;container:RefObject<HTMLDivElement|null>;
  onCameraChange:(camera:CanvasCamera)=>void;
  dispatch:(action:string,args?:Record<string,unknown>,lifecycle?:ActionDispatchLifecycleV1)=>void|Promise<unknown>;onWheel:(event:WheelEvent<HTMLDivElement>)=>void;
}) {
  const {i18n}=useTranslation();
  const locale=i18n.resolvedLanguage?.split("-")[0] as keyof typeof labels|undefined;
  const text=locale && labels[locale];
  const layers=useMemo(()=>{try{return (target==="mask"?maskLayers:pixelLayers)(documentJson,assetExtentsJson);}catch{return [];}},[documentJson,assetExtentsJson,target]);
  const tool=surfaceTools.get(activeUtility)??"layers";
  const color=brushColor;
  const setColor=(value:string)=>dispatch("setBrushColor",{value});
  const [coverage,setCoverage]=useState<{key:string;mask:Uint8Array}>();
  const [restoreProgress,setRestoreProgress]=useState<number|null>(null);
  const [maskCanvas,setMaskCanvas]=useState<HTMLCanvasElement|null>(null);
  const [message,setMessage]=useState("");
  const [hint,setHint]=useState("");
  const [error,setError]=useState("");
  const [progress,setProgress]=useState<number|null>(null);
  const [gesture,setGesture]=useState<readonly PixelPoint[]>([]);
  const abort=useRef<AbortController|null>(null);
  const working=useRef(false),submitted=useRef(false),mounted=useRef(true);
  const [pending,setPending]=useState(false);
  const points=useRef<PixelPoint[]>([]);
  const streamed=useRef<{gesture:string;sent:number;layerId:string;tool:Tool}|null>(null);
  const pointer=useRef<number|null>(null);
  const gestureGeneration=useRef<string|null>(null);
  const utilityVersion=()=>{const current=readUtility?.(),tool=current?.value==null?readTool?.():undefined;return current||tool?`${current?.generation??""}:${current?.revision??0}:${tool?.generation??""}:${tool?.revision??0}`:null;};
  const overlay=useRef<HTMLCanvasElement>(null);
  const epoch=useRef(0);
  const [navigation]=useState(()=>new GestureRecognizer());
  const pan=useRef<PixelPoint|null>(null);
  const space=useRef(false);
  const [viewportVersion,setViewportVersion]=useState(0);
  const [cursor,setCursor]=useState<PixelCursor|null>(null);
  const [anchor,setAnchor]=useState<PixelCursor|null>(null);
  const [announcement,setAnnouncement]=useState("");
  useEffect(()=>{
    const host=container.current;if(!host) return;
    const observer=new ResizeObserver(()=>setViewportVersion(v=>v+1));observer.observe(host);
    return ()=>observer.disconnect();
  },[container]);
  const selected=useMemo(()=>{try{return JSON.parse(selectionJson) as string[];}catch{return [];}},[selectionJson]);
  const active=layers.find(layer=>layer.id===selected[0]);
  const gestureRevision=pixelGestureRevision(active);
  const selectionKey=JSON.stringify([pixelSelectionJson,active?.id,active?.width,active?.height,target]);
  const source=useMemo(()=>{
    if(!pixelSelectionJson||!active)return null;
    try{
      const value=parsePixelLayerSelectionV1(JSON.parse(pixelSelectionJson));
      return value.layerId===active.id&&value.target===target&&value.width===active.width&&value.height===active.height?{spans:value.spans}:null;
    }catch(cause){return {error:cause instanceof Error?cause.message:String(cause)};}
  },[selectionKey]);
  const mask=source&&"spans" in source&&coverage?.key===selectionKey?coverage.mask:undefined;
  const selectionReady=!source||("spans" in source&&coverage?.key===selectionKey);

  const ready=!!active?.visible && progress===null && !pending && selectionReady;

  const abandonStream=()=>{
    const open=streamed.current;streamed.current=null;
    if(open&&open.sent>0)void dispatch("paintStroke",{layerId:open.layerId,tool:open.tool,xs:[],ys:[],phase:"abort",reason:"captureLost",gesture:open.gesture});
  };
  useEffect(()=>{
    epoch.current++;
    abort.current?.abort();working.current=false;abandonStream();
    setProgress(null);setGesture([]);points.current=[];pointer.current=null;setCursor(null);setAnchor(null);setAnnouncement("");
  },[gestureRevision,active?.id,active?.width,active?.height,target,activeUtility,pixelSelectionJson]);
  useEffect(()=>{
    setCoverage(undefined);setRestoreProgress(null);
    if(!source||!active)return;
    if("error" in source){setError(source.error!);return;}
    const controller=new AbortController();setRestoreProgress(0);
    void restoreSelection(source.spans!,active.width*active.height,{signal:controller.signal,onProgress:p=>setRestoreProgress(p.completed/p.total)}).then(mask=>{
      if(!controller.signal.aborted){setCoverage({key:selectionKey,mask});setRestoreProgress(null);}
    }).catch(cause=>{if(!controller.signal.aborted){setError(cause instanceof Error?cause.message:String(cause));setRestoreProgress(null);}});
    return ()=>controller.abort();
  },[selectionKey]);
  useEffect(()=>{mounted.current=true;return ()=>{mounted.current=false;abort.current?.abort();};},[]);
  useEffect(()=>{
    setMaskCanvas(null);
    if(!mask||!active) return;
    const controller=new AbortController(),w=active.width,h=active.height;
    void (async()=>{
      const canvas=document.createElement("canvas");canvas.width=w;canvas.height=h;
      const ctx=canvas.getContext("2d");if(!ctx) return;
      const image=ctx.createImageData(w,h);
      for(let from=0;from<mask.length;from+=32768) {
        if(controller.signal.aborted) return;
        for(let i=from;i<Math.min(from+32768,mask.length);i++) {
          if(!mask[i]) continue;
          const edge=i%w===0||i%w===w-1||i<w||i>=mask.length-w||!mask[i-1]||!mask[i+1]||!mask[i-w]||!mask[i+w];
          image.data.set(edge?[255,255,255,220]:[40,120,220,Math.round(mask[i]!*0.2)],i*4);
        }
        await new Promise<void>(resolve=>setTimeout(resolve,0));
      }
      if(controller.signal.aborted) return;
      ctx.putImageData(image,0,0);setMaskCanvas(canvas);
    })();
    return ()=>controller.abort();
  },[mask,active?.width,active?.height]);
  useEffect(()=>{
    const canvas=overlay.current,host=container.current,view=camera.current;
    if(!canvas || !host || !view) return;
    const box=host.getBoundingClientRect();
    const dpr=window.devicePixelRatio||1;
    canvas.width=Math.max(1,Math.round(box.width*dpr));canvas.height=Math.max(1,Math.round(box.height*dpr));canvas.style.width=box.width+"px";canvas.style.height=box.height+"px";
    const ctx=canvas.getContext("2d");
    if(!ctx || !active) return;
    ctx.scale(dpr,dpr);
    ctx.translate(box.width/2-view.x*view.zoom,box.height/2-view.y*view.zoom);
    ctx.scale(view.zoom,view.zoom);
    const m=active.matrix as [number,number,number,number,number,number];
    ctx.transform(...m);
    ctx.lineWidth=1/view.zoom;
    ctx.strokeStyle="#ffffff";ctx.setLineDash([4/view.zoom,4/view.zoom]);
    if(maskCanvas) {ctx.imageSmoothingEnabled=false;ctx.drawImage(maskCanvas,0,0);}
    if(gesture.length) {
      ctx.beginPath();
      const start=gesture[0]!,end=gesture[gesture.length-1]!;
      if(tool==="rectangle") ctx.rect(start[0],start[1],end[0]-start[0],end[1]-start[1]);
      else if(tool==="ellipse") ctx.ellipse((start[0]+end[0])/2,(start[1]+end[1])/2,Math.abs(end[0]-start[0])/2,Math.abs(end[1]-start[1])/2,0,0,Math.PI*2);
      else {
        ctx.moveTo(start[0],start[1]);
        for(const point of gesture) ctx.lineTo(point[0],point[1]);
        if(tool==="brush" || tool==="eraser") {ctx.setLineDash([]);ctx.lineWidth=brushSize;ctx.strokeStyle=target==="mask"?`rgb(${tool==="eraser"?0:maskValue} ${tool==="eraser"?0:maskValue} ${tool==="eraser"?0:maskValue})`:tool==="eraser"?"#ffffff":color;ctx.globalAlpha=brushOpacity;ctx.lineCap="round";ctx.lineJoin="round";}
      }
      ctx.stroke();
    }
    ctx.setLineDash([]);
    if(anchor&&cursor){const box=keyboardMarquee(anchor,cursor);ctx.setLineDash([4/view.zoom,4/view.zoom]);ctx.strokeStyle="#ffffff";ctx.strokeRect(box.x,box.y,box.width,box.height);ctx.setLineDash([]);}
    if(cursor){ctx.lineWidth=2/view.zoom;ctx.strokeStyle="#ffcc00";ctx.strokeRect(cursor.x,cursor.y,1,1);}
  },[active,cursor,anchor,maskCanvas,gesture,tool,color,target,maskValue,brushSize,brushOpacity,viewportVersion,camera.current?.x,camera.current?.y,camera.current?.zoom]);

  const cancel=()=>{gestureGeneration.current=null;epoch.current++;abort.current?.abort();working.current=false;abandonStream();points.current=[];pointer.current=null;setGesture([]);setProgress(null);};
  const run=async(work:(signal:AbortSignal)=>Promise<void>)=>{
    if(!active?.visible || !selectionReady || working.current || submitted.current) return;
    working.current=true;
    const controller=new AbortController(),version=epoch.current;
    abort.current=controller;setProgress(0);setError("");setMessage("");
    try {await work(controller.signal);}
    catch(cause) {if(epoch.current===version && !(cause instanceof DOMException && cause.name==="AbortError")) setError(cause instanceof Error?cause.message:String(cause));}
    finally {if(epoch.current===version){working.current=false;setProgress(null);}}
  };
  const dispatchEdit=async(action:string,payload:Record<string,unknown>)=>{
    submitted.current=true;
    try {
      const lifecycle:ActionDispatchLifecycleV1|undefined=text?{taskTitle:text.taskTitle,started:()=>{if(mounted.current){setPending(true);setProgress(null);}}}:undefined;
      const result=await dispatch(action,payload,lifecycle);
      if(!mounted.current)return;
      const kind=result&&typeof result==="object"&&"kind" in result?result.kind:undefined;
      if(kind==="refused") {
        if(result && typeof result==="object" && "detail" in result && result.detail==="interactive-job.cancelled")setMessage(text?.cancelled??"");
        else setError(text?.refused??"");
      }
      else if(kind==="superseded")setError(text?.superseded??"");
      else setMessage((kind==="applied"?text?.applied:text?.submitted)??"");
    } catch(cause) {if(mounted.current)setError(cause instanceof Error?cause.message:String(cause));}
    finally {submitted.current=false;if(mounted.current)setPending(false);}
  };
  const gestureMerge=(event:Pick<PointerEvent|KeyboardEvent,"shiftKey"|"altKey"|"ctrlKey"|"metaKey">):SelectionMerge=>{
    const subtract=event.altKey||event.ctrlKey||event.metaKey;
    if(event.shiftKey)return subtract?"intersect":"add";
    return subtract?"subtract":merge;
  };
  const select=async(method:"rectangle"|"ellipse"|"lasso"|"wand"|"all"|"invert"|"none",path:readonly PixelPoint[]=[],mode=merge)=>{
    if(method!=="none"&&!active)return;
    await dispatchEdit("selectPixels",{layerId:active?.id??"",target,expectedImageKey:active?.imageKey??null,width:active?.width??0,height:active?.height??0,method,mode,path:JSON.stringify(path)});
  };
  const selectAll=()=>{void run(signal=>signal.aborted?Promise.resolve():select("all", [], "replace"));};
  const clearSelection=()=>{if(!submitted.current){cancel();if(pixelSelectionJson)void select("none");}};
  const filterImage=(filter:string,amount=0)=>{if(!active||active.locked)return;const layerId=active.id;void run(()=>dispatchEdit("applyFilter",{layerId,filter,amount}));};
  const localPoint=(event:PointerEvent<HTMLDivElement>):PixelPoint=>{
    const host=container.current,view=camera.current;
    if(!host || !view || !active) throw new Error("No active image");
    const box=host.getBoundingClientRect();
    return layerPoint(active,view.x+(event.clientX-box.left-box.width/2)/view.zoom,view.y+(event.clientY-box.top-box.height/2)/view.zoom);
  };
  const pick=async(point:PixelPoint,signal:AbortSignal)=>{
    if(!active) return;
    const x=Math.floor(point[0]),y=Math.floor(point[1]);
    if(tool==="bucket") {if(!signal.aborted&&!active.locked&&x>=0&&y>=0&&x<active.width&&y<active.height)await dispatchEdit("fillRegion",{layerId:active.id,x:point[0],y:point[1]});return;}
    if(tool==="wand") {if(!signal.aborted&&x>=0&&y>=0&&x<active.width&&y<active.height)await select("wand",[point]);return;}
    const image=await decodeLayer(active,assetsJson,signal,p=>setProgress(p*0.2));
    if(x<0 || y<0 || x>=image.width || y>=image.height) return;
    if(tool==="eyedropper") {const offset=(y*image.width+x)*4;if(target==="mask")dispatch("setMaskValue",{value:maskCoverage(image.pixels[offset]!,image.pixels[offset+1]!,image.pixels[offset+2]!,image.pixels[offset+3]!)});else setColor("#"+[...image.pixels.slice(offset,offset+3)].map(v=>v.toString(16).padStart(2,"0")).join(""));return;}
  };
  const keyboardExtent=active?{width:active.width,height:active.height}:null;
  const keyboardPaint=(event:KeyboardEvent<HTMLDivElement>):boolean=>{
    if(event.ctrlKey||event.metaKey||event.altKey) return false;
    const view=camera.current;
    const painting=tool!=="layers"&&tool!=="hand";
    if(["+","=","-","0"].includes(event.key)&&view){const next=keyboardCameraStep(view,event.key);if(next){event.preventDefault();onCameraChange(next);setViewportVersion(v=>v+1);return true;}}
    if(!painting&&view){const next=keyboardCameraStep(view,event.key);if(next){event.preventDefault();onCameraChange(next);setViewportVersion(v=>v+1);return true;}return false;}
    if(!active||!keyboardExtent) return false;
    const origin=cursor??{x:Math.floor(keyboardExtent.width/2),y:Math.floor(keyboardExtent.height/2)};
    const moved=stepKeyboardCursor(origin,event.key,keyboardExtent,event.repeat?8:1);
    if(moved){
      event.preventDefault();event.stopPropagation();
      setAnchor(event.shiftKey?(anchor??origin):null);setCursor(moved);
      setAnnouncement(cursorAnnouncement(locale==="de"?"de":"en",moved,keyboardExtent));return true;
    }
    if(event.key!=="Enter"&&!(event.code==="Space"&&(tool==="brush"||tool==="eraser"))) return false;
    event.preventDefault();event.stopPropagation();
    if(event.repeat||!ready) return true;
    const at=cursor??origin;
    if(!cursor){setCursor(at);setAnnouncement(cursorAnnouncement(locale==="de"?"de":"en",at,keyboardExtent));}
    if(tool==="brush"||tool==="eraser") {
      if(active.locked) return true;
      const path=keyboardStampPath(at),layerId=active.id,stroke=tool;
      void run(async signal=>{if(!signal.aborted)await dispatchEdit("paintStroke",{layerId,tool:stroke,xs:path.map(sample=>sample[0]),ys:path.map(sample=>sample[1])});});
      return true;
    }
    if(tool==="bucket"||tool==="wand"||tool==="eyedropper") {void run(signal=>pick([at.x+0.5,at.y+0.5],signal));return true;}
    if(tool==="rectangle"||tool==="ellipse"||tool==="lasso") {
      const box=keyboardMarquee(anchor??at,at),method=tool==="ellipse"?"ellipse":"rectangle";
      setAnchor(null);
      void run(async signal=>{
        if(!signal.aborted)await select(method,[[box.x,box.y],[box.x+box.width,box.y+box.height]],gestureMerge(event));
      });
    }
    return true;
  };
  const down=(event:PointerEvent<HTMLDivElement>)=>{
    if(event.button!==0 && event.button!==1) return;
    event.stopPropagation();event.preventDefault();event.currentTarget.focus();event.currentTarget.setPointerCapture(event.pointerId);
    if(navigation.pointers.length===0)gestureGeneration.current=utilityVersion();
    const verdict=navigation.down({pointerId:event.pointerId,x:event.clientX,y:event.clientY});
    if(verdict.kind==="pinchBegin") {cancel();gestureGeneration.current=utilityVersion();pan.current=null;return;}
    if(verdict.kind!=="single") return;
    if(event.button===1 || tool==="hand" || space.current) {cancel();gestureGeneration.current=utilityVersion();pan.current=[event.clientX,event.clientY];return;}
    setHint(active?"":text?.noLayer??"");
    if(!ready || !active || (active.locked&&["brush","eraser","bucket"].includes(tool))) return;
    if(pointer.current!==null) {cancel();return;}
    pointer.current=event.pointerId;
    try {
      const point=localPoint(event);points.current=[point];setGesture([point]);
      if(tool==="brush"||tool==="eraser")streamed.current={gesture:`paint:${Date.now()}:${++strokePress}`,sent:0,layerId:active.id,tool};
      if(["wand","bucket","eyedropper"].includes(tool)) {pointer.current=null;setGesture([]);void run(signal=>pick(point,signal));}
    } catch(cause) {setError(String(cause));cancel();}
  };
  const move=(event:PointerEvent<HTMLDivElement>)=>{
    if(gestureGeneration.current!==null&&utilityVersion()!==gestureGeneration.current){for(const tracked of [...navigation.pointers])navigation.up(tracked.pointerId);pan.current=null;cancel();return;}
    const verdict=navigation.move({pointerId:event.pointerId,x:event.clientX,y:event.clientY});
    if(verdict.kind==="pinch") {
      const box=container.current?.getBoundingClientRect();
      if(box && camera.current) {
        const step={...verdict.step,centroidX:verdict.step.centroidX-box.left,centroidY:verdict.step.centroidY-box.top};
        onCameraChange(canvasPinchCamera(camera.current,step,box.width,box.height));setViewportVersion(v=>v+1);
      }
      return;
    }
    if(verdict.kind!=="single") return;
    if(pan.current && camera.current) {
      const view=camera.current;
      onCameraChange({...view,x:view.x-(event.clientX-pan.current[0])/view.zoom,y:view.y-(event.clientY-pan.current[1])/view.zoom});
      pan.current=[event.clientX,event.clientY];setViewportVersion(v=>v+1);return;
    }
    if(pointer.current!==event.pointerId) return;
    try {
      const point=localPoint(event),last=points.current[points.current.length-1]!;
      if(Math.hypot(point[0]-last[0],point[1]-last[1])<0.5) return;
      const open=streamed.current;
      const rolled=open?rolloverStroke(points.current,open.sent):null;
      if(open&&rolled){
        points.current=rolled.points as PixelPoint[];open.sent=rolled.sent;
        void dispatch("paintStroke",{layerId:open.layerId,tool:open.tool,xs:rolled.batch.map(sample=>sample[0]),ys:rolled.batch.map(sample=>sample[1]),phase:"stream",gesture:open.gesture});
      } else if(!open) {
        const limit=strokeLimitState(points.current.length);
        if(limit==="full") {setError(text?.strokeLimit??"");return;}
        if(limit==="warn") setMessage(text?.strokeNearing??"");
      }
      points.current.push(point);setGesture([...points.current]);
      if(open&&points.current.length-open.sent>=STROKE_STREAM_BATCH){
        const batch=points.current.slice(open.sent);open.sent=points.current.length;
        void dispatch("paintStroke",{layerId:open.layerId,tool:open.tool,xs:batch.map(point=>point[0]),ys:batch.map(point=>point[1]),phase:"stream",gesture:open.gesture});
      }
    } catch(cause) {setError(String(cause));cancel();}
  };
  const up=(event:PointerEvent<HTMLDivElement>)=>{
    if(gestureGeneration.current!==null&&utilityVersion()!==gestureGeneration.current){for(const tracked of [...navigation.pointers])navigation.up(tracked.pointerId);pan.current=null;cancel();return;}
    gestureGeneration.current=null;
    const verdict=navigation.up(event.pointerId);
    if(verdict.kind!=="single" || pan.current) {pan.current=null;cancel();return;}
    if(pointer.current!==event.pointerId || !active) return;
    const path=points.current;
    try {if(path.length<STROKE_POINT_CAP) path.push(localPoint(event));} catch(cause) {setError(String(cause));cancel();return;}
    const open=streamed.current;streamed.current=null;
    points.current=[];pointer.current=null;setGesture([]);
    if(event.currentTarget.hasPointerCapture(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId);
    if(!path.length) return;
    const start=path[0]!,end=path[path.length-1]!;
    if(tool==="brush"||tool==="eraser") {
      const rest=open&&open.sent>0?path.slice(open.sent):path;
      const payload={layerId:open?.layerId??active.id,tool,xs:rest.map(point=>point[0]),ys:rest.map(point=>point[1]),...(open&&open.sent>0?{phase:"commit",gesture:open.gesture}:{})};
      let ran=false;
      void run(async signal=>{ran=true;if(!signal.aborted&&!active.locked)await dispatchEdit("paintStroke",payload);});
      if(!ran&&open&&open.sent>0)void dispatch("paintStroke",{layerId:open.layerId,tool:open.tool,xs:[],ys:[],phase:"abort",reason:"captureLost",gesture:open.gesture});
      return;
    }
    void run(async signal=>{
      if(tool==="rectangle" || tool==="ellipse" || tool==="lasso") {
        if(signal.aborted) return;
        if(tool==="lasso" && path.length<3) return;
        await select(tool,tool==="lasso"?path:[start,end],gestureMerge(event));
      }
    });
  };
  if(!text) return null;
  return <>
    <canvas ref={overlay} aria-hidden="true" className="pointer-events-none absolute inset-0 z-30" />
    <div tabIndex={0} role="application" aria-label={text.imageEditor} aria-description={text.keyboard} {...sharedBorderlessBoxProps} className={"absolute inset-0 z-30 touch-none outline-none"+(tool==="layers"?" pointer-events-none":"")}
      onPointerDown={down} onPointerMove={move} onPointerUp={up} onPointerCancel={event=>{navigation.up(event.pointerId);pan.current=null;cancel();}} onLostPointerCapture={()=>{if(pointer.current!==null)cancel();}} onWheel={onWheel}
      onBlur={()=>{space.current=false;pan.current=null;for(const tracked of [...navigation.pointers])navigation.up(tracked.pointerId);if(pointer.current!==null)cancel();}}
      onKeyUp={event=>{if(event.code==="Space"){event.preventDefault();space.current=false;}}}
      onKeyDown={event=>{
        if(keyboardPaint(event)) return;
        if(event.code==="Space"){event.preventDefault();space.current=true;}
        if(!event.ctrlKey&&!event.metaKey&&!event.altKey) {
          if(event.key==="["||event.key==="]"){event.preventDefault();dispatch("setBrushSize",{value:Math.max(1,Math.min(2048,brushSize+(event.key==="["?-1:1)))});}
        }
        if(event.key==="Escape"){event.preventDefault();setAnchor(null);if(working.current||pointer.current!==null)cancel();else clearSelection();}
        if((event.ctrlKey||event.metaKey)&&event.key.toLowerCase()==="a"&&active){event.preventDefault();event.stopPropagation();selectAll();}
        if((event.ctrlKey||event.metaKey)&&event.key.toLowerCase()==="d"){event.preventDefault();event.stopPropagation();clearSelection();}
        if(target==="pixels"&&(event.key==="Delete"||event.key==="Backspace")){event.preventDefault();event.stopPropagation();filterImage("clear");}
      }}/>
    <p role="status" aria-live="polite" className="sr-only">{announcement}</p>
    {pending && <p role="status" className="pointer-events-none absolute bottom-0 left-0 z-40 text-xs">{text.pending}</p>}
    {!pending && (progress!==null || restoreProgress!==null) && (
      <progress aria-label={text.busy} className="pointer-events-none absolute bottom-0 left-0 z-40" max={1} value={progress??restoreProgress??0} />
    )}
    {message && <p role="status" className="sr-only">{message}</p>}
    {hint && <p role="status" className="pointer-events-none absolute bottom-0 left-0 z-40 text-xs">{hint}</p>}
    {error && <p role="alert" className="pointer-events-none absolute bottom-0 left-0 z-40 text-xs text-destructive">{text.error}: {error}</p>}
  </>;
}
