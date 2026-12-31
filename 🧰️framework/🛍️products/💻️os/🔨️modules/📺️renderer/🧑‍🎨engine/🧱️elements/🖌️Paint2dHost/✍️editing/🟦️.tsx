import {registerHeldReleaseSourceV1} from "../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { parsePixelLayerSelectionV1, type PixelLayerSelectionV1 } from "@semio-tech/framework/pixels/selection";
import { world3dSelectionActionArgs } from "../../🌐️World3dHost/🖱️interaction-domain-args/🟦️.ts";
import { maskCoverage } from "../../../../../../../../🔨️modules/🔲️pixels/🧩️compositing/🗂️layers/🟦️.ts";
/** 🧰️ Accessible pixel tools over the authoritative paint scene and command channel. */
import { useContext, useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent, type WheelEvent, type RefObject } from "../../⚛️react-port/🟦️.ts";
import { GestureRecognizer, type ActionDispatchLifecycleV1 } from "@semio-tech/framework";
import { canvasPinchCamera, type CanvasCamera } from "../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import { useShellScopeOptional, useTranslation, SharedBorderRow, sharedBorderlessBoxProps ,SHELL_KEYBINDINGS,formatKeybindingShortcut,resolveControlKeybindingRaw,useUiKeybindingsByControlId} from "@semio-tech/ui-react";
import { keyboardEventMatchesChord } from "../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { validateExtent, type PixelImage, type PixelPoint, type SelectionMerge } from "@semio-tech/framework/pixels/editing";
import { STROKE_POINT_CAP, cursorAnnouncement, keyboardCameraStep, keyboardMarquee, keyboardStampPath, rolloverStroke, stepKeyboardCursor, strokeLimitState, type PixelCursor ,keyboardLinePath} from "./⌨️keyboard/🟦️.ts";
import { layerPoint, pixelLayers, maskLayers, pixelGestureRevision, restoreSelection, paintSelectionOverlay, type PixelLayer } from "./🟦️.ts";
import {windowAverage,windowCoverage} from "../../../../../../../../🔨️modules/🔲️pixels/💧️sample/🟦️.ts";
import {preparePixelSourceBytes,prepareBlankPixelSource,pixelReadbackView} from "./📥️source/🟦️.ts";
import {parsePaint2dAssets} from "../🖼️images/🟦️.ts";
import {DEFAULT_PAINT_TOOLS,alignSource,crossPath,guideGeometry,isRetouchTool,isStrokeTool,keyboardStrokePath,retouchFits,simplifiedPath,retouchStrokeArgs,setRetouchSource,sourceCursorPoint,strokePreview,surfaceTools,toolRefusal,usesSource,type PaintTools,type RetouchSource,type Tool,type ToolRefusal,straightRetouchEnd} from "./🖌️tools/🟦️.ts";
import {HeldPreviews,type PressLedger} from "./📌️held-previews/🟦️.ts";
import {gradientArgs,gradientKey,paintGradientPreview,type GradientDraft} from "./🌈️gradient/🟦️.ts";
import {LiveStroke} from "./🖌️live-stroke/🟦️.ts";
import {previewStack,type PreviewStack} from "./🖌️live-stroke/🪟️layers/🟦️.ts";
import {RegionPreview,regionImageKeys} from "./🖌️live-stroke/🗺️regions/🟦️.ts";
import {PendingLayers,type PendingPaint,type Picture,type Target} from "./📌️pending-layers/🟦️.ts";
import {Paint2dNoPixelLayer,noPixelLayerNoticeV1} from "./🪧️no-layer/🟦️.tsx";
import {pressOf,Resends} from "./📮️resend/🟦️.ts";
import {TransientNoticePortContext} from "../../🏛️ShellHost/🍞️transient-notice/📣️port/🟦️.ts";
import {LiveRetouch,type Retouch} from "../../../../../../../../🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts";
import {decodeImageSource} from "../../../../../../../../🔨️modules/🔲️pixels/🖼️image/📥️decode/🟦️.ts";
import {documentCanvas,type TransformPreview} from "./🔄️transform/🟦️.ts";
import {marqueeReleaseV1,staleSelectionSourceV1} from "./🖱️marquee/🟦️.ts";

const labels = {
  en: {
    imageEditor: "Image editor",
    keyboard: "Arrows move the pixel cursor. Shift and arrows extend a selection. Enter or Space paints, fills or selects. For a selection, Shift+Enter adds, Alt+Enter subtracts, and Shift+Alt+Enter intersects. Plus, minus and 0 zoom. Middle mouse or Space pans. With the gradient tool, arrows move the start and after Enter the end, Shift by 10 pixels, Enter applies. S sets the clone or heal source. Escape cancels the current gesture or preparation. {line} or Shift+click paints a straight line from the end of the last stroke (brush, pencil, eraser, retouching).",
    busy: "Preparing edit",
    submitted: "Edit submitted",
    applied: "Edit applied",
    cancelled: "Edit cancelled",
    taskTitle: "Image edit",
    pending: "Editing image; progress and cancellation are available in Tasks.",
    refused: "The edit could not be applied. Try again on the current image.",
    lost: "Some paint strokes could not be saved.",
    superseded: "A newer action replaced this edit.",
    error: "Image edit failed",
    strokeNearing: "This stroke is nearing its segment length; painting continues in segments within one undo step",
    strokeLimit: "Selection path limit reached; release to apply",
    noLayer: "Select a pixel layer to edit",
    locked: "This layer is locked. Unlock it to edit its pixels",
    hidden: "This layer is hidden. Show it to edit its pixels",
    transparent: "Nothing is painted here; the foreground colour stays.",
    stillWorking: "The last change is still being applied. Try again in a moment.",
    pixelsOnly: "Retouching works on layer pixels, not on the mask",
    contentLayer: "Painting changes pixels. Choose Turn into pixels first; the text or shape is then no longer editable.",
    alphaLocked: "The layer's transparent pixels are locked. Unlock them to erase.",
    noSource: "Choose a source point, Alt-click the image, or press S at the pixel cursor",
    sourceSet: "Source point set",
    chooseSource: "Choose source point",
    sourcePicking: "Tap the image to choose a source point. Escape cancels.",
    retouchLimit: "Stroke limit reached: the stroke ends here and is applied. Draw another to continue",
    gradientStart: "Gradient start",
    gradientEnd: "Gradient end",
    gradientDegenerate: "Move the gradient end away from its start",
  },
  de: {
    imageEditor: "Bildeditor",
    keyboard: "Pfeiltasten bewegen den Pixelcursor. Umschalt und Pfeiltasten erweitern die Auswahl. Eingabe oder Leertaste malt, füllt oder wählt aus. Bei einer Auswahl fügt Umschalt+Eingabe hinzu, Alt+Eingabe zieht ab und Umschalt+Alt+Eingabe bildet die Schnittmenge. Plus, Minus und 0 zoomen. Mittlere Maustaste oder Leertaste verschiebt die Ansicht. Beim Verlaufswerkzeug bewegen die Pfeiltasten den Anfang und nach der Eingabetaste das Ende, mit Umschalt um 10 Pixel, die Eingabetaste wendet an. S setzt die Quelle für Kopieren und Reparieren. Escape bricht die aktuelle Geste oder Vorbereitung ab. {line} oder Umschalt+Klick malt eine gerade Linie vom Ende des letzten Strichs (Pinsel, Stift, Radierer, Retusche).",
    busy: "Bearbeitung vorbereiten",
    submitted: "Bearbeitung übermittelt",
    applied: "Bearbeitung angewendet",
    cancelled: "Bearbeitung abgebrochen",
    taskTitle: "Bildbearbeitung",
    pending: "Bild wird bearbeitet; Fortschritt und Abbruch sind unter Aufgaben verfügbar.",
    refused: "Die Bearbeitung konnte nicht angewendet werden. Auf dem aktuellen Bild erneut versuchen.",
    lost: "Einige Pinselstriche konnten nicht gespeichert werden.",
    superseded: "Eine neuere Aktion hat diese Bearbeitung ersetzt.",
    error: "Bildbearbeitung fehlgeschlagen",
    strokeNearing: "Dieser Strich erreicht bald seine Segmentlänge; das Malen läuft in Segmenten innerhalb eines Rückgängig-Schritts weiter",
    strokeLimit: "Pfadgrenze der Auswahl erreicht; zum Anwenden loslassen",
    noLayer: "Eine Pixelebene zum Bearbeiten auswählen",
    locked: "Diese Ebene ist gesperrt. Zum Bearbeiten der Pixel entsperren",
    hidden: "Diese Ebene ist ausgeblendet. Zum Bearbeiten der Pixel einblenden",
    transparent: "Hier ist nichts gemalt; die Vordergrundfarbe bleibt.",
    stillWorking: "Die letzte Änderung wird noch angewendet. Gleich erneut versuchen.",
    pixelsOnly: "Retusche wirkt auf die Ebenenpixel, nicht auf die Maske",
    contentLayer: "Malen ändert Pixel. Zuerst „In Pixel umwandeln“ wählen; Text oder Form sind danach nicht mehr bearbeitbar.",
    alphaLocked: "Die transparenten Pixel der Ebene sind gesperrt. Zum Radieren entsperren.",
    noSource: "Quellpunkt wählen, Alt-Klick ins Bild oder S am Pixelcursor",
    sourceSet: "Quellpunkt gesetzt",
    chooseSource: "Quellpunkt wählen",
    sourcePicking: "Im Bild den Quellpunkt antippen. Escape bricht ab.",
    retouchLimit: "Strichgrenze erreicht: der Strich endet hier und wird angewendet. Zum Weitermachen neu ansetzen",
    gradientStart: "Verlaufsanfang",
    gradientEnd: "Verlaufsende",
    gradientDegenerate: "Das Verlaufsende vom Anfang weg bewegen",
  },
} as const;
/** 🌊️ How many new samples a stroke gathers before it streams them as one `paintStroke{phase:"stream"}` tick — the wgpu
 * host's `RASTER_STROKE_STREAM_BATCH` (`🗺️surface/🎨️paint/✍️gesture`). */
const STROKE_STREAM_BATCH=16;
let strokePress=0;
/** 🖊️ The pressures of a pen's samples, by sample; a mouse or finger has none and paints at full strength. */
const samplePressure=new WeakMap<PixelPoint,number>();
const pressureArgs=(path:readonly PixelPoint[]):{ps?:number[]}=>path.some(point=>samplePressure.has(point))?{ps:path.map(point=>samplePressure.get(point)??1)}:{};
/** 🪪️ One id per finished gesture, unique in this window: what the guest's press ledger names. */
const nextPress=()=>`paint:${Date.now()}:${++strokePress}`;
/** 🧊️ What a frozen preview shows: copies of its canvases, where each lies and the layers it replaces underneath. */
type FrozenPreview={parts:{element:HTMLCanvasElement;matrix:readonly number[]}[];hidden:readonly string[]};

type ExactImage={width:number;height:number;pixels:Uint8Array};

/** 🫧️ A transparent layer allocates samples only if a pending preview needs them. */
type PendingPictureV1=Picture&{readonly blankBytes?:number};

export function blankPendingPictureV1(width:number,height:number,allocate:(size:number)=>Uint8Array=size=>new Uint8Array(size)):PendingPictureV1 {
  let image:ExactImage|undefined;
  return {key:"",blankBytes:width*height*4,get image(){return image??={width,height,pixels:allocate(width*height*4)};}};
}

/** 🖼️ A waiting preview already owns the base for its next stroke. */
export function pendingStrokeBaseV1(pending:Pick<PendingLayers,"image"|"admits">,id:string,target:Target,shown:()=>PendingPictureV1|undefined):{key:string;image:ExactImage}|null {
  const waiting=pending.image(id,target);
  if(waiting)return {key:"",image:waiting};
  const picture=shown();
  if(!picture||picture.blankBytes!==undefined&&!pending.admits(id,target,picture.blankBytes))return null;
  const image=picture.image;
  return image?{key:picture.key,image}:null;
}

/** 🔬️ The exact straight-alpha samples of one scene asset; a browser canvas would round translucent pixels. */
async function exactImage(asset:{mime?:string;data:string},signal:AbortSignal):Promise<ExactImage> {
  const image=await decodeImageSource({mime:asset.mime??"image/png",data:asset.data,maxSourceBytes:asset.data.length,maxBytes:asset.data.length,maxPixels:16777216,maxChunks:65536},{signal,workBudget:262144,workGrant:{maximumItems:262144,maximumCopyBytes:536870912,maximumCapacityBytes:536870912,maximumReleaseBytes:0,maximumDepth:1}});
  return {width:image.width,height:image.height,pixels:image.pixels};
}

/** 🎨️ The bytes of a preview colour written as `#rrggbb` or `rgb(r g b)`. */
function previewColor(color:string):[number,number,number] {
  const parts=color.startsWith("#")?[1,3,5].map(at=>parseInt(color.slice(at,at+2),16)):(color.match(/\d+/g)??[]).map(Number);
  return [parts[0]??0,parts[1]??0,parts[2]??0];
}

/** 💧️ Reads the window of `size` around the pixel at `x`, `y` of a layer image without copying the rest of it, with that
 * pixel's place inside the window, or `null` outside the image. */
async function sampleLayer(layer:PixelLayer,assetsJson:string,x:number,y:number,size:number,target:"pixels"|"mask",signal:AbortSignal,onProgress:(fraction:number)=>void):Promise<(ExactImage&{x:number;y:number})|null> {
  validateExtent(layer.width,layer.height);
  if(signal.aborted) throw new DOMException("Cancelled","AbortError");
  const inside=(width:number,height:number)=>x>=0&&y>=0&&x<width&&y<height;
  if(!layer.imageKey) return inside(layer.width,layer.height)?{width:1,height:1,x:0,y:0,pixels:(await prepareBlankPixelSource(1,1,target,{signal,onProgress})).pixels}:null;
  const asset=parsePaint2dAssets(assetsJson)[layer.imageKey];
  if(!asset?.data) throw new Error("Layer image is unavailable");
  const bytes=await preparePixelSourceBytes(asset.data,{signal,onProgress});
  const bitmap=await createImageBitmap(new Blob([bytes],{type:asset.mime}));
  try {
    if(signal.aborted) throw new DOMException("Cancelled","AbortError");
    validateExtent(bitmap.width,bitmap.height);
    if(!inside(bitmap.width,bitmap.height)) return null;
    const reach=Math.floor(size/2),left=Math.max(0,x-reach),top=Math.max(0,y-reach),width=Math.min(bitmap.width,x+reach+1)-left,height=Math.min(bitmap.height,y+reach+1)-top;
    const canvas=document.createElement("canvas");canvas.width=width;canvas.height=height;
    const context=canvas.getContext("2d",{willReadFrequently:true});
    if(!context) throw new Error("Pixel canvas is unavailable");
    context.drawImage(bitmap,left,top,width,height,0,0,width,height);
    return {width,height,x:x-left,y:y-top,pixels:pixelReadbackView(context.getImageData(0,0,width,height).data)};
  } finally { bitmap.close(); }
}

export function PixelEditingOverlay({suspended=false,documentJson,assetsJson,assetExtentsJson,selectionJson,pixelSelectionJson,activeUtility,readUtility,readTool,brushSize,brushOpacity,brushColor,paintTarget:target,maskValue,fillTolerance,selectionMerge:merge="replace",brushHardness=1,paintTools=DEFAULT_PAINT_TOOLS,camera,container,dispatch,onWheel,onCameraChange,onPreview,composited,sampleComposite}:{
  /** 🛌️ Another tool edits the layer: this overlay takes no input but keeps showing what is not in a picture yet. */
  suspended?:boolean;
  documentJson:string;assetsJson:string;assetExtentsJson:string;selectionJson:string;pixelSelectionJson?:string;activeUtility:string;readUtility?:()=>Readonly<{value:string|null;generation:number;revision?:number;pending?:boolean}>;readTool?:()=>Readonly<{value:string|null;generation:number;revision?:number;pending?:boolean}>;brushSize:number;brushOpacity:number;brushColor:string;paintTarget:"pixels"|"mask";maskValue:number;fillTolerance?:number;
  selectionMerge?:SelectionMerge;brushHardness?:number;paintTools?:PaintTools;camera:RefObject<{x:number;y:number;zoom:number}>;container:RefObject<HTMLDivElement|null>;
  onCameraChange:(camera:CanvasCamera,ended:boolean)=>void;
  /** 🙈️ Takes layers out of the composite underneath while a retouch preview shows them itself. */
  onPreview?:(preview:TransformPreview)=>void;
  /** ⏳️ Whether the composite underneath shows the current document. */
  composited?:()=>boolean;
  /** 👁️ The colour the composite underneath shows around a world position. */
  sampleComposite?:(x:number,y:number,size:number)=>Uint8Array|undefined;
  dispatch:(action:string,args?:Record<string,unknown>,lifecycle?:ActionDispatchLifecycleV1)=>void|Promise<unknown>;onWheel:(event:WheelEvent<HTMLDivElement>)=>void;
}) {
  const gestureRoot=useShellScopeOptional()?.rootRef;
  const heldStrokes=useRef(new Set<{promise:Promise<void>;resolve:()=>void}>());
  const activeHold=useRef<{promise:Promise<void>;resolve:()=>void}|null>(null);
  const releaseHold=(hold:typeof activeHold.current,after:Promise<unknown>=Promise.resolve())=>{
    if(!hold)return;
    if(activeHold.current===hold)activeHold.current=null;
    void after.then(()=>{heldStrokes.current.delete(hold);hold.resolve();},()=>{heldStrokes.current.delete(hold);hold.resolve();});
  };
  useEffect(()=>{
    if(!gestureRoot)return;
    const unregister=registerHeldReleaseSourceV1(gestureRoot,()=>heldStrokes.current.size?Promise.all([...heldStrokes.current].map(hold=>hold.promise)).then(()=>{}):null);
    return ()=>{unregister();for(const hold of heldStrokes.current)hold.resolve();heldStrokes.current.clear();activeHold.current=null;};
  },[gestureRoot]);
  const {i18n}=useTranslation();
  const locale=i18n.resolvedLanguage?.split("-")[0] as keyof typeof labels|undefined;
  const text=locale && labels[locale];
  const layers=useMemo(()=>{try{return (target==="mask"?maskLayers:pixelLayers)(documentJson,assetExtentsJson);}catch{return [];}},[documentJson,assetExtentsJson,target]);
  const tool=surfaceTools.get(activeUtility)??"layers";
  const color=brushColor;
  const setColor=(value:string)=>dispatch("setBrushColor",{value});
  const [coverage,setCoverage]=useState<{source:PixelLayerSelectionV1;mask:Uint8Array}>();
  const [restoreProgress,setRestoreProgress]=useState<number|null>(null);
  const [maskCanvas,setMaskCanvas]=useState<HTMLCanvasElement|null>(null);
  const clip=useRef<HTMLCanvasElement|null>(null);
  const retouchSource=useRef<RetouchSource|null>(null);
  const [sourcePick,setSourcePick]=useState<{layerId:string;tool:Tool;target:"pixels"|"mask";version:string|null}|null>(null);
  const sourcePointer=useRef<{pointerId:number;layerId:string;tool:Tool;target:"pixels"|"mask";version:string|null}|null>(null);
  const strokeEnds=useRef(new Map<string,PixelPoint>());
  const shiftHeld=useRef(false);
  const lineGuide=useRef<SVGPathElement>(null);
  const controlKeys=useUiKeybindingsByControlId();
  const lineKeys=resolveControlKeybindingRaw("ui.paint.straightLine",controlKeys)??SHELL_KEYBINDINGS["ui.paint.straightLine"]!;
  const strokeOffset=useRef<PixelPoint|null>(null);
  const gradient=useRef<GradientDraft|null>(null);
  const hover=useRef<PixelPoint|null>(null);
  const guides=useRef<SVGGElement>(null);
  const brushOutline=useRef<SVGCircleElement>(null);
  const sourceCross=useRef<SVGPathElement>(null);
  const [message,setMessage]=useState("");
  const [hint,setHint]=useState("");
  const [error,setError]=useState("");
  const [progress,setProgress]=useState<number|null>(null);
  const abort=useRef<AbortController|null>(null);
  const working=useRef(false),submitted=useRef(false),mounted=useRef(true);
  const [pending,setPending]=useState(false);
  const points=useRef<PixelPoint[]>([]);
  const streamed=useRef<{gesture:string;sent:number;layerId:string;tool:Tool;pending:number;inflight:Set<Promise<void>>;failed:boolean;cancelled:boolean;finish?:()=>void}|null>(null);
  const releasedStream=useRef<typeof streamed.current>(null);
  const pointer=useRef<number|null>(null);
  const selectedAtPress=useRef<string|null>(null);
  const gestureGeneration=useRef<string|null>(null);
  const utilityVersion=()=>{const current=readUtility?.(),tool=current?.value==null?readTool?.():undefined;return current||tool?`${current?.generation??""}:${current?.revision??0}:${tool?.generation??""}:${tool?.revision??0}`:null;};
  const overlay=useRef<HTMLCanvasElement>(null);
  const strokeLayer=useRef<HTMLCanvasElement>(null);
  const liveCanvas=useRef<HTMLCanvasElement>(null);
  const live=useRef<{stroke:LiveStroke;pixels:ImageData}|null>(null);
  const exact=useRef<{data:string;image:ExactImage;above:Map<string,ExactImage>;others:Map<string,ExactImage>}|null>(null);
  const retouched=useRef<{preview:LiveRetouch;original:Uint8Array;pixels:ImageData;stack:PreviewStack|null;region:RegionPreview|null;replaced:boolean;dirty:{left:number;top:number;right:number;bottom:number}|null}|null>(null);
  const regionCanvas=useRef<HTMLCanvasElement>(null);
  const [stack,setStack]=useState<PreviewStack|null>(null);
  const aboveCanvases=useRef(new Map<string,HTMLCanvasElement>());
  const settling=useRef<number|null>(null);
  const settlementFrames=useRef(new Set<number>());
  const scheduleSettlement=(callback:FrameRequestCallback)=>{const id=requestAnimationFrame(time=>{settlementFrames.current.delete(id);callback(time);});settlementFrames.current.add(id);};
  const holding=useRef<{press:string;timer:number;layerId:string;matrix:readonly number[];path:readonly PixelPoint[]}|null>(null);
  const [previews]=useState(()=>new HeldPreviews());
  const [resends]=useState(()=>new Resends());
  const notify=useContext(TransientNoticePortContext);
  const [pendingLayers]=useState(()=>new PendingLayers());
  const pendingCanvas=useRef<HTMLCanvasElement>(null);
  const decoded=useRef(new Map<string,ExactImage>());
  const ended=useRef(new Set<string>()),replacedByPending=useRef<readonly string[]|null>(null);
  const strokePath=useRef<PixelPoint[]>([]);
  const staged=useRef<{preview:RegionPreview|null;tiles:{data:ImageData;x:number;y:number}[]}>({preview:null,tiles:[]}),handover=useRef(false);
  const frozen=useRef(new Map<string,FrozenPreview>());
  const heldLayer=useRef<HTMLDivElement>(null);
  const releasing=useRef(false),editing=useRef(0);
  const awaiting=useRef(false),heldGradient=useRef<{draft:GradientDraft;tools:PaintTools;opacity:number}|null>(null);
  const settled=useRef(0);
  const modifiers=useRef<Pick<PointerEvent,"shiftKey"|"altKey"|"ctrlKey"|"metaKey">>({shiftKey:false,altKey:false,ctrlKey:false,metaKey:false});
  const released=useRef<Uint8Array|null>(null);
  const box=useRef<DOMRect|null>(null);
  const frame=useRef<number|null>(null);
  const redrawAll=useRef(false);
  const moved=useRef(false);
  const draw=useRef<(all:boolean)=>void>(()=>{});
  const clearLive=()=>{
    const canvas=liveCanvas.current;
    if(canvas){canvas.getContext("2d")?.clearRect(0,0,canvas.width,canvas.height);canvas.style.opacity="";canvas.style.mixBlendMode="";}
    const region=regionCanvas.current;
    if(region)region.getContext("2d")?.clearRect(0,0,region.width,region.height);
    live.current=null;retouched.current=null;releasing.current=false;handover.current=false;setStack(null);
  };
  const layerAsset=()=>active?.imageKey?parsePaint2dAssets(assetsJson)[active.imageKey]:undefined;
  const release=()=>{
    if(!holding.current)return;
    clearTimeout(holding.current.timer);holding.current=null;heldGradient.current=null;releasing.current=true;schedulePaint(true);
  };
  /** 👁️ What this publication says about one layer's or mask's picture. */
  const picture=(layerId:string,of:"pixels"|"mask")=>{
    let key:string|null|undefined;
    try{key=(of==="mask"?maskLayers:pixelLayers)(documentJson,assetExtentsJson).find(layer=>layer.id===layerId)?.imageKey;}catch{return undefined;}
    if(!key)return undefined;
    const asset=parsePaint2dAssets(assetsJson)[key] as {digest?:string;named?:string;data?:string}|undefined;
    return {named:asset?.named??asset?.digest??key,shown:!asset?key:asset.data===undefined?undefined:asset.digest??key};
  };
  const frozenHidden=()=>[...frozen.current.values()].flatMap(held=>held.hidden);
  const previewHidden=()=>[...new Set([...frozenHidden(),...(hiddenByPreview()??[]),...(replacedByPending.current??[])])];
  /** 🔑️ Names the picture an image key shows now: its content, or `undefined` while that is still coming. */
  const pictureKey=(imageKey:string):string|undefined=>{const asset=parsePaint2dAssets(assetsJson)[imageKey] as {digest?:string;data?:string}|undefined;return asset?.data===undefined?undefined:asset.digest??asset.data;};
  const shownPicture=(layerId:string,of:"pixels"|"mask")=>{
    let layer;
    try{layer=(of==="mask"?maskLayers:pixelLayers)(documentJson,assetExtentsJson).find(entry=>entry.id===layerId);}catch{return undefined;}
    if(!layer)return undefined;
    if(!layer.imageKey)return blankPendingPictureV1(layer.width,layer.height);
    const key=pictureKey(layer.imageKey);
    return key===undefined?undefined:{key,image:decoded.current.get(key)};
  };
  const documentPictures=()=>{
    const images=new Map<string,ExactImage>(),names:string[]=[];
    for(const imageKey of regionImageKeys(documentJson)){const key=pictureKey(imageKey),image=key===undefined?undefined:decoded.current.get(key);if(image){images.set(imageKey,image);names.push(imageKey+key);}}
    return {images,signature:documentJson+names.join()};
  };
  /** 🧩️ Composites queued tiles of the waiting strokes, for up to eight milliseconds a frame or all of them when `now`, and
   * shows them together once none is left, so no frame holds part of a stroke. The live preview of a just finished stroke
   * stays until that same frame. */
  const paintPending=(now:boolean)=>{
    const canvas=pendingCanvas.current,context=canvas?.getContext("2d");
    if(!canvas||!context)return;
    const started=performance.now(),spent=()=>!now&&performance.now()-started>=8;
    if(pendingLayers.advance(spent)){schedulePaint(false);return;}
    for(const press of ended.current)if(!pendingLayers.has(press))ended.current.delete(press);
    if(pendingLayers.empty&&canvas.width)dropPending();
    if(pendingLayers.empty&&!canvas.width)return;
    const {images,signature}=documentPictures(),preview=pendingLayers.preview(documentJson,images,signature);
    if(!preview)return;
    if(staged.current.preview!==preview)staged.current={preview,tiles:[]};
    const {tiles}=staged.current;
    const {waiting,replaces}=preview.paint((image,x,y)=>{const data=context.createImageData(image.width,image.height);data.data.set(image.pixels);tiles.push({data,x,y});},spent);
    if(waiting){schedulePaint(false);return;}
    if(canvas.width!==preview.page.width||canvas.height!==preview.page.height){canvas.width=preview.page.width;canvas.height=preview.page.height;canvas.style.width=preview.page.width+"px";canvas.style.height=preview.page.height+"px";}
    for(const {data,x,y} of tiles.splice(0))context.putImageData(data,x,y);
    if(replaces&&!replacedByPending.current){replacedByPending.current=preview.layers;onPreview?.({hidden:previewHidden(),punched:null});}
    if(handover.current){handover.current=false;clearLive();}
  };
  /** 🧹️ Takes the waiting strokes' composite away once the surface underneath shows all of it. */
  const dropPending=()=>{
    let turns=0;
    const wait=()=>{
      if(!pendingLayers.empty)return;
      if(turns++===0||composited?.()===false){scheduleSettlement(wait);return;}
      pendingLayers.clear();
      const canvas=pendingCanvas.current;
      if(canvas){canvas.width=0;canvas.height=0;}
      if(replacedByPending.current){replacedByPending.current=null;onPreview?.({hidden:previewHidden(),punched:null});}
    };
    wait();
  };
  const settlePending=()=>{
    if(pendingLayers.empty)return;
    pendingLayers.settle(ended.current,shownPicture);
    schedulePaint(false);
  };
  /** ⏱️ A guest that names no presses is given `patience` milliseconds before its drawn stroke is taken back. */
  const expire=(press:string,patience:number)=>{window.setTimeout(()=>{if(mounted.current&&!previews.correlated&&pendingLayers.has(press))drop(previews.remove(press));},patience);};
  /** 🖊️ Draws the finished stroke of `press` into its layer's buffer and shows it from there; `false` where this surface
   * cannot composite the document or the buffer does not fit, and the preview stays above the picture instead. */
  const drawHeld=(press:string,paint:PendingPaint|null):boolean=>{
    if(!active||!paint||!pendingCanvas.current?.getContext("2d")||!documentCanvas(documentJson))return false;
    const base=pendingStrokeBaseV1(pendingLayers,active.id,target,()=>shownPicture(active.id,target));
    if(!base||!pendingLayers.add(press,active.id,target,base,paint))return false;
    const {images,signature}=documentPictures();
    if(!pendingLayers.preview(documentJson,images,signature)){
      pendingLayers.settle(new Set([press]),()=>undefined);pendingLayers.advance(()=>false);
      if(pendingLayers.empty)pendingLayers.clear();
      return false;
    }
    previews.add(press,active.id,target,picture(active.id,target)?.shown??picture(active.id,target)?.named??"");
    return true;
  };
  /** 🧾️ The stroke just finished as the edit will apply it, `null` for one this surface cannot redraw. */
  const finishedPaint=(path:readonly PixelPoint[],offset:readonly [number,number]|null,draft:GradientDraft|null):PendingPaint|null=>{
    const unit=(value:number)=>Math.max(0,Math.min(1,value)),byte=(value:number)=>Math.round(unit(value)*255),selection=mask;
    if(tool==="gradient"){
      if(!draft||target!=="pixels")return null;
      const rgba=(color:string)=>[...previewColor(color),255] as [number,number,number,number];
      return {kind:"gradient",selection,effect:{kind:"gradient",shape:paintTools.gradientShape,start:[Math.round(draft.start[0]),Math.round(draft.start[1])],end:[Math.round(draft.end[0]),Math.round(draft.end[1])],stops:paintTools.gradientStops.map(stop=>({at:stop.at,color:rgba(stop.color)})),dither:paintTools.gradientDither,opacity:byte(brushOpacity)}};
    }
    if(isRetouchTool(tool)){
      if(target!=="pixels")return null;
      const by=offset??[0,0];
      const retouch:Retouch=tool==="clone"||tool==="heal"?{kind:tool,offset:[by[0],by[1]]}:tool==="smudge"?{kind:tool}:{kind:tool,range:paintTools.tonalRange};
      return {kind:"retouch",selection,retouch,settings:{size:Math.max(16,Math.min(16384,Math.round(brushSize*16))),hardness:byte(brushHardness),strength:byte(brushOpacity)},path:path.map(point=>[Math.round(point[0]*16),Math.round(point[1]*16)] as const)};
    }
    if(tool!=="brush"&&tool!=="eraser"&&tool!=="pencil")return null;
    const shape={size:Math.max(0.1,Math.min(4096,brushSize)),opacity:unit(brushOpacity),hardness:tool==="pencil"?1:unit(brushHardness)};
    const points=path.map(point=>[Math.round(point[0]*64)/64,Math.round(point[1]*64)/64] as const);
    return {kind:"stroke",selection,points,brush:target==="mask"?{...shape,alpha:tool==="eraser"?0:Math.round(maskValue)}:{...shape,color:[...previewColor(color),255],erase:tool==="eraser"}};
  };
  /** 🧹️ Takes ended previews away: the live one by releasing it, the frozen ones once the composite underneath shows their pixels. */
  const currentStyle=useRef("");
  currentStyle.current=JSON.stringify([target,brushSize,brushOpacity,brushColor,brushHardness,maskValue]);
  const gradientStyle=useRef("");
  gradientStyle.current=JSON.stringify(paintTools.gradientStops);
  const fillStyle=useRef("");
  fillStyle.current=String(fillTolerance);
  const magicStyle=useRef("");
  magicStyle.current=String(paintTools.magicContiguous);
  const style=(action:string)=>action==="paintGradient"?`${currentStyle.current}:${gradientStyle.current}`:action==="magicErase"?`${currentStyle.current}:${fillStyle.current}:${magicStyle.current}`:action==="fillRegion"?`${currentStyle.current}:${fillStyle.current}`:currentStyle.current;
  /** 📣️ Tells the person once that strokes are lost. */
  const tellLost=(lost:number)=>{
    if(lost<1||!text)return;
    if(notify)notify(text.lost,"warning","paint.strokes-lost");else setHint(text.lost);
  };
  /** 📬️ Sends the failed edits again, once no stroke is in flight. */
  const flushResends=()=>{if(pointer.current===null)for(const edit of resends.take())void dispatchEdit(edit.action,{...edit.args});};
  const drop=(gone:readonly {press:string}[])=>{
    if(gone.length===0)return;
    for(const held of gone)if(pendingLayers.has(held.press))ended.current.add(held.press);
    settlePending();
    if(holding.current&&gone.some(held=>held.press===holding.current!.press))release();
    const leaving=gone.flatMap(held=>{const found=frozen.current.get(held.press);frozen.current.delete(held.press);return found?[found]:[];});
    if(leaving.length===0)return;
    let turns=0;
    const wait=()=>{
      if(turns++===0||composited?.()===false){scheduleSettlement(wait);return;}
      for(const held of leaving)for(const part of held.parts)part.element.remove();
      if(leaving.some(held=>held.hidden.length>0))onPreview?.({hidden:previewHidden(),punched:null});
    };
    wait();
  };
  /** ⏳️ Holds the finished preview of `press` over the surface until the publication says it is there. A guest that names no presses is also given `patience` milliseconds without the layer naming a new image. */
  const hold=(press:string,patience:number,path:readonly PixelPoint[]=[])=>{
    if(!active)return;
    if(holding.current?.press!==press){
      const now=picture(active.id,target);
      previews.add(press,active.id,target,now?.shown??now?.named??"");
    }
    if(holding.current)clearTimeout(holding.current.timer);
    holding.current={press,layerId:holding.current?.press===press?holding.current.layerId:active.id,matrix:holding.current?.press===press?holding.current.matrix:active.matrix,path:holding.current?.press===press?holding.current.path:path,
      timer:window.setTimeout(()=>{if(!previews.correlated){if(awaiting.current)hold(press,patience,path);else drop(previews.remove(press));}},patience)};
  };
  /** 🧊️ Copies what the live canvases still hold of the last finished press, so that the next one can use them. */
  const freeze=()=>{
    if(handover.current)paintPending(true);
    const held=holding.current;
    if(!held||!previews.entries.some(entry=>entry.press===held.press))return;
    clearTimeout(held.timer);holding.current=null;
    const region=retouched.current?.region,page=documentCanvas(documentJson),hidden=hiddenByPreview()??[];
    if(region){const context=regionCanvas.current?.getContext("2d");if(context)region.paint((image,x,y)=>{const data=context.createImageData(image.width,image.height);data.data.set(image.pixels);context.putImageData(data,x,y);},()=>false);}
    const parts:FrozenPreview["parts"]=[];
    const copy=(source:HTMLCanvasElement,matrix:readonly number[],left=0,top=0,width=source.width,height=source.height)=>{
      const element=document.createElement("canvas");element.width=width;element.height=height;
      element.getContext("2d")?.drawImage(source,left,top,width,height,0,0,width,height);
      element.className=source.className;element.style.cssText=source.style.cssText;element.style.width=width+"px";element.style.height=height+"px";element.dataset.heldPress=held.press;
      const [a,b,c,d,e,f]=matrix as [number,number,number,number,number,number];
      parts.push({element,matrix:[a,b,c,d,a*left+c*top+e,b*left+d*top+f]});
    };
    const shownStroke=liveCanvas.current;
    if(heldGradient.current){
      const layer=layers.find(entry=>entry.id===held.layerId),source=document.createElement("canvas");
      source.width=layer?.width??0;source.height=layer?.height??0;
      const context=source.getContext("2d");
      if(layer&&context){paintGradientPreview(context,heldGradient.current.tools,heldGradient.current.draft,layer,clip.current);source.className=shownStroke?.className??"";source.style.opacity=String(heldGradient.current.opacity);copy(source,held.matrix);}
      heldGradient.current=null;
    }else if(shownStroke&&(live.current||retouched.current)){
      if(region&&page&&regionCanvas.current)copy(regionCanvas.current,[1,0,0,1,page.x,page.y]);
      const whole=!!region||!!retouched.current?.stack||held.path.length===0,reach=Math.ceil(brushSize/2)+2;
      const left=whole?0:Math.max(0,Math.floor(Math.min(...held.path.map(point=>point[0]))-reach)),top=whole?0:Math.max(0,Math.floor(Math.min(...held.path.map(point=>point[1]))-reach));
      const right=whole?shownStroke.width:Math.min(shownStroke.width,Math.ceil(Math.max(...held.path.map(point=>point[0]))+reach)),bottom=whole?shownStroke.height:Math.min(shownStroke.height,Math.ceil(Math.max(...held.path.map(point=>point[1]))+reach));
      if(right>left&&bottom>top)copy(shownStroke,held.matrix,left,top,right-left,bottom-top);
      for(const layer of layers){const above=aboveCanvases.current.get(layer.id);if(above)copy(above,layer.matrix);}
    }
    for(const part of parts)heldLayer.current?.append(part.element);
    frozen.current.set(held.press,{parts,hidden});
    clearLive();
  };
  const stopSettling=()=>{if(settling.current!==null){cancelAnimationFrame(settling.current);settling.current=null;clearLive();}};
  const dropLive=()=>{
    if(settling.current!==null)return;
    const shown=retouched.current?.stack||retouched.current?.replaced;
    if(!shown&&!releasing.current){if(live.current||retouched.current)clearLive();return;}
    if(!live.current&&!retouched.current){releasing.current=false;return;}
    if(shown)onPreview?.({hidden:[...new Set(frozenHidden())],punched:null});
    let turns=0;
    const wait=()=>{if(turns++===0||composited?.()===false)settling.current=requestAnimationFrame(wait);else{settling.current=null;clearLive();}};
    wait();
  };
  const schedulePaint=(all:boolean)=>{
    redrawAll.current||=all;
    if(frame.current===null)frame.current=requestAnimationFrame(()=>{frame.current=null;const full=redrawAll.current;redrawAll.current=false;draw.current(full);});
  };
  const moveCamera=(next:CanvasCamera,ended:boolean)=>{moved.current=!ended;onCameraChange(next,ended);schedulePaint(true);};
  const settleCamera=()=>{if(moved.current&&camera.current)moveCamera(camera.current,true);};
  const settle=useRef(settleCamera);settle.current=settleCamera;
  useEffect(()=>()=>{settle.current();if(frame.current!==null){cancelAnimationFrame(frame.current);frame.current=null;}},[]);
  const epoch=useRef(0);
  const [navigation]=useState(()=>new GestureRecognizer());
  const pan=useRef<PixelPoint|null>(null);
  const space=useRef(false);
  const spaceTap=useRef<{claimed:boolean;utility:string;layer:string|undefined;target:"pixels"|"mask";version:string|null}|null>(null);
  const [viewportVersion,setViewportVersion]=useState(0);
  const [cursor,setCursor]=useState<PixelCursor|null>(null);
  const [anchor,setAnchor]=useState<PixelCursor|null>(null);
  const [announcement,setAnnouncement]=useState("");
  useEffect(()=>{
    const host=container.current;if(!host) return;
    const observer=new ResizeObserver(()=>{box.current=null;setViewportVersion(v=>v+1);});observer.observe(host);
    return ()=>observer.disconnect();
  },[container]);
  const selected=useMemo(()=>{try{return JSON.parse(selectionJson) as string[];}catch{return [];}},[selectionJson]);
  const chosenLayer=layers.find(layer=>layer.id===selected[0]);
  /** 🎯️ With nothing selected a painting tool aims at the topmost visible, unlocked pixel layer; nothing else does. */
  const fallbackLayer=chosenLayer===undefined&&selected.length===0&&target==="pixels"&&(isStrokeTool(tool)||isRetouchTool(tool)||tool==="gradient"||tool==="bucket"||tool==="magicEraser")?[...layers].reverse().find(layer=>layer.visible&&!layer.locked):undefined;
  const active=chosenLayer??fallbackLayer;
  /** 👁️ The layer the paint goes to is selected as the paint starts. */
  const selectPaintTarget=()=>{if(fallbackLayer)void dispatch("interactionSelect",world3dSelectionActionArgs("layers","layer",[fallbackLayer.id],"replace"));};
  const noLayer=noPixelLayerNoticeV1({target,loaded:documentJson!=="",layers:layers.length,active:active!==undefined,tool,pressed:hint!==""&&hint===text?.noLayer});
  const gestureRevision=pixelGestureRevision(active);
  const strokeKey=()=>active?JSON.stringify([active.id,tool,target,active.width,active.height]):"";
  const {id:layerId,width:layerWidth,height:layerHeight}=active??{};
  const source=useMemo<PixelLayerSelectionV1|{error:string}|null>(()=>{
    if(!pixelSelectionJson||layerId===undefined)return null;
    try{
      const value=parsePixelLayerSelectionV1(JSON.parse(pixelSelectionJson));
      return value.layerId===layerId&&value.target===target&&value.width===layerWidth&&value.height===layerHeight?value:null;
    }catch(cause){return {error:cause instanceof Error?cause.message:String(cause)};}
  },[pixelSelectionJson,layerId,layerWidth,layerHeight,target]);
  const mask=coverage&&coverage.source===source?coverage.mask:undefined;
  const selectionReady=!source||mask!==undefined;

  const ready=!!active?.visible && selectionReady && (isStrokeTool(tool)||tool==="gradient"||(progress===null && !pending));

  /** 🌊️ Sends a tick or the abort of a streamed stroke, remembering it for a resend. */
  const stream=(payload:Record<string,unknown>)=>{
    const open=payload.phase==="stream"?streamed.current:null;
    resends.sent({action:"paintStroke",args:payload},style("paintStroke"));
    if(open)open.pending++;
    const settle=(failed:boolean)=>{if(!open){if(failed&&mounted.current)setError(text?.refused??"");return;}if(open.cancelled)return;open.failed ||= failed;open.pending--;if(open.pending===0)open.finish?.();};
    try{const sent=Promise.resolve(dispatch("paintStroke",payload)).then(result=>{const kind=result&&typeof result==="object"&&"kind" in result?result.kind:undefined;settle(kind==="refused"||kind==="rejected"||kind==="busy"||kind==="superseded");},()=>settle(true));if(open){open.inflight.add(sent);void sent.then(()=>open.inflight.delete(sent));}return sent;}catch{settle(true);return Promise.resolve();}
  };
  const abandonStream=()=>{
    const open=streamed.current;streamed.current=null;
    if(open)open.cancelled=true;
    if(open&&open.sent>0)return Promise.all([...open.inflight,stream({layerId:open.layerId,tool:open.tool,xs:[],ys:[],phase:"abort",reason:"captureLost",press:open.gesture})]);
    return Promise.resolve();
  };
  useEffect(()=>{
    if(pointer.current!==null&&isStrokeTool(tool)&&active?.locked)setHint(text?.locked??"");
    if(holding.current&&holding.current.layerId!==active?.id)freeze();
    epoch.current++;
    abort.current?.abort();working.current=false;releaseHold(activeHold.current,abandonStream());
    setProgress(null);points.current=[];gradient.current=null;strokeOffset.current=null;schedulePaint(true);pointer.current=null;setCursor(null);setAnchor(null);setAnnouncement("");
  },[gestureRevision,active?.id,active?.width,active?.height,target,activeUtility,pixelSelectionJson]);
  useEffect(()=>{
    setCoverage(undefined);setRestoreProgress(null);
    if(!source)return;
    if("error" in source){setError(source.error);return;}
    const controller=new AbortController();setRestoreProgress(0);
    void restoreSelection(source.spans,source.width*source.height,{signal:controller.signal,onProgress:p=>setRestoreProgress(p.completed/p.total)}).then(mask=>{
      if(!controller.signal.aborted){setCoverage({source,mask});setRestoreProgress(null);}
    }).catch(cause=>{if(!controller.signal.aborted){setError(cause instanceof Error?cause.message:String(cause));setRestoreProgress(null);}});
    return ()=>controller.abort();
  },[source]);
  useEffect(()=>{mounted.current=true;return ()=>{mounted.current=false;abort.current?.abort();const open=releasedStream.current;releasedStream.current=null;if(open){open.cancelled=true;stream({layerId:open.layerId,tool:open.tool,xs:[],ys:[],phase:"abort",reason:"captureLost",press:open.gesture});}};},[]);
  useEffect(()=>{
    setMaskCanvas(null);clip.current=null;
    if(!mask||!active) return;
    const controller=new AbortController(),w=active.width,h=active.height;
    void (async()=>{
      const canvas=document.createElement("canvas");canvas.width=w;canvas.height=h;
      const ctx=canvas.getContext("2d");if(!ctx) return;
      const image=ctx.createImageData(w,h),alpha=ctx.createImageData(w,h);
      try{await paintSelectionOverlay(mask,w,image.data,alpha.data,{signal:controller.signal});}catch{return;}
      if(controller.signal.aborted) return;
      const coverageCanvas=document.createElement("canvas");coverageCanvas.width=w;coverageCanvas.height=h;
      coverageCanvas.getContext("2d")?.putImageData(alpha,0,0);clip.current=coverageCanvas;
      ctx.putImageData(image,0,0);setMaskCanvas(canvas);
    })();
    return ()=>controller.abort();
  },[mask,active?.width,active?.height]);
  const sampled=isRetouchTool(tool)&&target==="pixels";
  const sourceData=sampled&&active?.imageKey?parsePaint2dAssets(assetsJson)[active.imageKey]?.data:undefined;
  const rebuilt=sampled&&active?previewStack(documentJson,active.id):null;
  const otherKeys=!sampled||!active?[]:rebuilt?rebuilt.above.map(layer=>layer.imageKey):regionImageKeys(documentJson).filter(key=>key!==active.imageKey);
  const otherData=otherKeys.map(key=>{const asset=parsePaint2dAssets(assetsJson)[key];return key+(asset?.digest??asset?.data??"");}).join();
  useEffect(()=>{
    if(!sourceData){if(sampled&&layerAsset())exact.current=null;return;}
    if(exact.current?.data===sourceData+otherData)return;
    const controller=new AbortController(),assets=parsePaint2dAssets(assetsJson),asset=assets[active!.imageKey!]!;
    const predicted=released.current,known=exact.current as {above:Map<string,ExactImage>;others:Map<string,ExactImage>}|null;
    released.current=null;
    exact.current=predicted&&predicted.length===active!.width*active!.height*4?{data:"",image:{width:active!.width,height:active!.height,pixels:predicted},above:known?.above??new Map(),others:known?.others??new Map()}:null;
    void (async()=>{
      const image=await exactImage({mime:asset.mime,data:sourceData},controller.signal),others=new Map<string,ExactImage>(),above=new Map<string,ExactImage>();
      for(const key of otherKeys){const other=assets[key];if(other?.data&&!others.has(key))others.set(key,await exactImage({mime:other.mime,data:other.data},controller.signal));}
      for(const layer of rebuilt?.above??[]){const found=others.get(layer.imageKey);if(found)above.set(layer.id,found);}
      if(controller.signal.aborted)return;
      exact.current={data:sourceData+otherData,image,above,others};schedulePaint(true);
    })().catch(cause=>{if(!controller.signal.aborted)setError(cause instanceof Error?cause.message:String(cause));});
    return ()=>controller.abort();
  },[sourceData,otherData]);
  awaiting.current=!!layerAsset()&&layerAsset()!.data===undefined;
  const composes=(isStrokeTool(tool)||tool==="gradient"||!pendingLayers.empty)&&!!documentCanvas(documentJson);
  const pictures=composes?regionImageKeys(documentJson).map(key=>key+(pictureKey(key)??"")).join():"";
  useEffect(()=>{
    if(!composes)return;
    const controller=new AbortController(),assets=parsePaint2dAssets(assetsJson),wanted=new Map<string,string>();
    for(const imageKey of regionImageKeys(documentJson)){const key=pictureKey(imageKey);if(key!==undefined)wanted.set(key,imageKey);}
    for(const key of decoded.current.keys())if(!wanted.has(key))decoded.current.delete(key);
    void (async()=>{
      for(const [key,imageKey] of wanted){
        if(decoded.current.has(key))continue;
        const asset=assets[imageKey]!,image=await exactImage({mime:asset.mime,data:asset.data!},controller.signal);
        if(controller.signal.aborted)return;
        decoded.current.set(key,image);
      }
      settlePending();schedulePaint(false);
    })().catch(cause=>{if(!controller.signal.aborted)setError(cause instanceof Error?cause.message:String(cause));});
    return ()=>controller.abort();
  },[composes,pictures]);
  useEffect(()=>{settlePending();if(!pendingLayers.empty)schedulePaint(false);},[documentJson,assetsJson]);
  useEffect(()=>{
    let presses:Record<string,PressLedger>|undefined,session:string|undefined;
    try{({presses,session}=JSON.parse(documentJson) as {presses?:Record<string,PressLedger>;session?:string});}catch{presses=undefined;}
    const restart=previews.restart(session);
    resends.restarted(session);
    drop(restart.gone);
    drop(previews.observe({presses,picture}));
    const failed=resends.observe(presses??{},style);
    for(const press of failed.gone)drop(previews.remove(press));
    tellLost(restart.lost+failed.lost);
    flushResends();
  },[documentJson,assetsJson]);
  const hiddenByPreview=()=>retouched.current?.stack?.hidden??(retouched.current?.replaced?retouched.current.region!.layers:null);
  useEffect(()=>{const hidden=previewHidden();if(hidden.length>0&&settling.current===null&&!holding.current)onPreview?.({hidden,punched:null});},[documentJson]);
  useEffect(()=>()=>{if(settling.current!==null)cancelAnimationFrame(settling.current);for(const id of settlementFrames.current)cancelAnimationFrame(id);settlementFrames.current.clear();if(hiddenByPreview()||frozenHidden().length>0)onPreview?.({hidden:[],punched:null});},[]);
  const placeGuides=()=>{
    const group=guides.current,ring=brushOutline.current,cross=sourceCross.current,host=container.current,view=camera.current;
    if(!group||!ring||!cross)return;
    const shown=!!active&&!!host&&!!view&&isStrokeTool(tool);
    const line=lineGuide.current,from=shown&&shiftHeld.current&&pointer.current===null&&hover.current?strokeEnds.current.get(strokeKey()):undefined;
    if(line){line.style.display=from?"":"none";if(from)line.setAttribute("d",`M ${from[0]} ${from[1]} L ${hover.current![0]} ${hover.current![1]}`);}
    const at:PixelPoint|null=hover.current??(cursor?[cursor.x+0.5,cursor.y+0.5]:null);
    ring.style.display=shown&&at?"":"none";
    const source=shown&&usesSource(tool)&&retouchSource.current?.layerId===active!.id?retouchSource.current:null;
    cross.style.display=source?"":"none";
    if(!shown)return;
    group.setAttribute("transform",guideGeometry(active!.matrix,view!,box.current??=host!.getBoundingClientRect()));
    if(at){ring.setAttribute("cx",String(at[0]));ring.setAttribute("cy",String(at[1]));ring.setAttribute("r",String(brushSize/2));}
    if(source)cross.setAttribute("d",crossPath(sourceCursorPoint(source,at),Math.max(4,brushSize/4)));
  };
  const sizeLive=()=>{
    const canvas=liveCanvas.current;
    if(canvas&&active&&(canvas.width!==active.width||canvas.height!==active.height)){canvas.width=active.width;canvas.height=active.height;canvas.style.width=active.width+"px";canvas.style.height=active.height+"px";}
    return canvas;
  };
  const feedRetouch=(point:PixelPoint)=>{
    const state=retouched.current;
    if(!state||!active)return;
    const rect=state.preview.extend([Math.round(point[0]*16),Math.round(point[1]*16)]);
    if(rect)showRetouched(rect);
  };
  const showRetouched=(rect:{x:number;y:number;width:number;height:number})=>{
    const state=retouched.current!,width=active!.width,out=state.pixels.data,next=state.preview.pixels;
    if(state.region){state.region.change(active!.id,rect,next);schedulePaint(false);return;}
    for(let y=rect.y;y<rect.y+rect.height;y++)for(let at=(y*width+rect.x)*4,end=at+rect.width*4;at<end;at+=4){
      const same=!state.stack&&next[at]===state.original[at]&&next[at+1]===state.original[at+1]&&next[at+2]===state.original[at+2]&&next[at+3]===state.original[at+3];
      out[at]=next[at]!;out[at+1]=next[at+1]!;out[at+2]=next[at+2]!;out[at+3]=same?0:next[at+3]!;
    }
    const dirty=state.dirty;
    state.dirty={left:Math.min(dirty?.left??rect.x,rect.x),top:Math.min(dirty?.top??rect.y,rect.y),right:Math.max(dirty?.right??0,rect.x+rect.width),bottom:Math.max(dirty?.bottom??0,rect.y+rect.height)};
  };
  const beginRetouch=()=>{
    const waiting=active?pendingLayers.image(active.id,"pixels"):undefined;
    const canvas=sizeLive(),context=canvas?.getContext("2d"),ready=waiting&&exact.current?{...exact.current,image:waiting}:exact.current;
    if(!context||!active||!ready||!isRetouchTool(tool)||ready.image.width!==active.width||ready.image.height!==active.height)return;
    const offset=strokeOffset.current??[0,0],byte=(value:number)=>Math.round(Math.max(0,Math.min(1,value))*255);
    const retouch:Retouch=tool==="clone"||tool==="heal"?{kind:tool,offset:[offset[0],offset[1]]}:tool==="smudge"?{kind:tool}:{kind:tool,range:paintTools.tonalRange};
    const preview=new LiveRetouch(retouch,{size:Math.max(16,Math.min(16384,Math.round(brushSize*16))),hardness:byte(brushHardness),strength:byte(brushOpacity)},{width:active.width,height:active.height},ready.image.pixels,mask);
    const rebuilt=onPreview&&pendingLayers.empty?previewStack(documentJson,active.id):null,shown=rebuilt&&rebuilt.above.every(layer=>ready.above.has(layer.id))?rebuilt:null;
    const pictures=documentPictures();
    if(active.imageKey)pictures.images.set(active.imageKey,ready.image);
    for(const [key,image] of ready.others)if(!pictures.images.has(key))pictures.images.set(key,image);
    const region=onPreview&&!rebuilt?RegionPreview.create(documentJson,[...pendingLayers.drawn().filter(entry=>entry.id!==active.id||entry.target!=="pixels"),{id:active.id,target:"pixels",image:{...ready.image,pixels:ready.image.pixels.slice()}}],pictures.images):null,page=regionCanvas.current;
    if(region&&page){page.width=region.page.width;page.height=region.page.height;page.style.width=region.page.width+"px";page.style.height=region.page.height+"px";}
    const pixels=context.createImageData(active.width,active.height);
    context.clearRect(0,0,active.width,active.height);
    canvas!.style.opacity=shown?String(shown.opacity):"";canvas!.style.mixBlendMode=shown?shown.blend:"";
    if(shown){pixels.data.set(preview.pixels);context.putImageData(pixels,0,0);}
    retouched.current={preview,original:ready.image.pixels,pixels,stack:shown,region,replaced:false,dirty:null};
    if(shown){setStack(shown);onPreview!({hidden:shown.hidden,punched:null});}
    for(const known of points.current)feedRetouch(known);
  };
  /** 🪢️ Once a retouch path gets close to a limit of its edit, drops samples within a quarter pixel from the part not yet
   * simplified and previews the path again; `false` when the newest sample no longer fits even then. */
  const makeRoom=():boolean=>{
    const spacing=Math.max(1,brushSize/8);
    if(retouchFits(points.current,spacing,0.875))return true;
    if(points.current.length>=settled.current+64){
      const from=Math.max(0,settled.current-1);
      points.current=[...points.current.slice(0,from),...simplifiedPath(points.current.slice(from))] as PixelPoint[];
      settled.current=points.current.length;
      const rect=retouched.current?.preview.reset();
      if(rect)showRetouched(rect);
      for(const known of points.current)feedRetouch(known);
    }
    return retouchFits(points.current,spacing,1);
  };
  const extendLive=(point:PixelPoint)=>{
    if(isRetouchTool(tool)){if(retouched.current)feedRetouch(point);else beginRetouch();return;}
    if(live.current){live.current.stroke.extend(point);return;}
    if(!active||!isStrokeTool(tool))return;
    const canvas=sizeLive(),context=canvas?.getContext("2d");
    if(!context)return;
    const style=strokePreview(tool,{target,color,maskValue,opacity:brushOpacity,hardness:brushHardness});
    const pixels=context.createImageData(active.width,active.height);
    const stroke=new LiveStroke({width:active.width,height:active.height,size:brushSize,hardness:style.hardness,opacity:style.opacity,ink:style.paint==="checker"?{kind:"checker"}:{kind:"color",color:previewColor(style.color)},selection:mask},pixels.data);
    context.clearRect(0,0,active.width,active.height);
    canvas!.style.mixBlendMode=style.blend;
    live.current={stroke,pixels};
    for(const known of points.current)stroke.extend(known);
  };
  /** 🗺️ Composites the queued tiles of a region preview for up to eight milliseconds, and the rest in the next frames. */
  const paintRegion=()=>{
    const state=retouched.current,context=regionCanvas.current?.getContext("2d");
    if(!state?.region||!context)return;
    const started=performance.now();
    const {waiting,replaces}=state.region.paint((image,x,y)=>{const data=context.createImageData(image.width,image.height);data.data.set(image.pixels);context.putImageData(data,x,y);},()=>performance.now()-started>=8);
    if(waiting)schedulePaint(false);
    if(replaces&&!state.replaced){state.replaced=true;onPreview!({hidden:state.region.layers,punched:null});}
  };
  /** 📍️ Lays a preview canvas over its layer, clipped to the page. */
  const place=(element:HTMLCanvasElement,matrix:readonly number[],view:{x:number;y:number;zoom:number},area:{width:number;height:number})=>{
    const page=documentCanvas(documentJson);
    element.style.transform=guideGeometry(matrix,view,area);
    element.style.imageRendering=view.zoom*Math.hypot(matrix[0]!,matrix[1]!)>=1?"pixelated":"auto";
    const [a,b,c,d,e,f]=matrix as [number,number,number,number,number,number],determinant=a*d-b*c;
    element.style.clipPath=page&&determinant?"polygon("+[[page.x,page.y],[page.x+page.width,page.y],[page.x+page.width,page.y+page.height],[page.x,page.y+page.height]].map(([x,y])=>`${(d*(x!-e)-c*(y!-f))/determinant}px ${(a*(y!-f)-b*(x!-e))/determinant}px`).join(",")+")":"";
  };
  const showLive=(view:{x:number;y:number;zoom:number},area:{width:number;height:number})=>{
    const canvas=sizeLive();
    if(!canvas||!active)return;
    const page=documentCanvas(documentJson);
    place(canvas,active.matrix,view,area);
    if(page&&regionCanvas.current)place(regionCanvas.current,[1,0,0,1,page.x,page.y],view,area);
    if(page&&pendingCanvas.current)place(pendingCanvas.current,[1,0,0,1,page.x,page.y],view,area);
    paintPending(false);
    for(const layer of layers){const element=aboveCanvases.current.get(layer.id);if(element)place(element,layer.matrix,view,area);}
    if(!points.current.length){if(holding.current||handover.current)paintRegion();else dropLive();return;}
    if(!live.current&&!retouched.current)extendLive(points.current[points.current.length-1]!);
    const changed=live.current?.stroke.takeChanged();
    if(changed)canvas.getContext("2d")?.putImageData(live.current!.pixels,0,0,changed.x,changed.y,changed.width,changed.height);
    const state=retouched.current,dirty=state?.dirty;
    if(state&&dirty){canvas.getContext("2d")?.putImageData(state.pixels,0,0,dirty.left,dirty.top,dirty.right-dirty.left,dirty.bottom-dirty.top);state.dirty=null;}
    paintRegion();
  };
  draw.current=(all:boolean)=>{
    placeGuides();
    const canvas=overlay.current,strokes=strokeLayer.current,host=container.current,view=camera.current;
    if(!canvas || !strokes || !host || !view) return;
    const area=box.current??=host.getBoundingClientRect();
    const dpr=window.devicePixelRatio||1,width=Math.max(1,Math.round(area.width*dpr)),height=Math.max(1,Math.round(area.height*dpr));
    let cleared=all;
    for(const layer of [canvas,strokes]) if(layer.width!==width||layer.height!==height) {layer.width=width;layer.height=height;layer.style.width=area.width+"px";layer.style.height=area.height+"px";cleared=true;}
    const prepare=(context:CanvasRenderingContext2D,clear:boolean)=>{
      context.setTransform(1,0,0,1,0,0);if(clear)context.clearRect(0,0,width,height);
      context.setTransform(dpr,0,0,dpr,0,0);
      context.translate(area.width/2-view.x*view.zoom,area.height/2-view.y*view.zoom);
      context.scale(view.zoom,view.zoom);
      context.transform(...active!.matrix as [number,number,number,number,number,number]);
    };
    const freehand=isStrokeTool(tool),path=points.current;
    showLive(view,area);
    for(const held of frozen.current.values())for(const part of held.parts)place(part.element,part.matrix,view,area);
    const ink=strokes.getContext("2d");
    if(ink && (cleared||!path.length) && !active) {ink.setTransform(1,0,0,1,0,0);ink.clearRect(0,0,width,height);}
    if(ink && active) {
      if(cleared||!path.length) prepare(ink,true);
      if(tool==="gradient"||heldGradient.current) {
        prepare(ink,true);
        const held=gradient.current?null:heldGradient.current;
        strokes.style.opacity=String(held?.opacity??brushOpacity);strokes.style.mixBlendMode="normal";
        const shownDraft=gradient.current??held?.draft;
        if(shownDraft)paintGradientPreview(ink,held?.tools??paintTools,shownDraft,active,clip.current);
      }
    }
    if(!cleared && freehand && path.length) return;
    const ctx=canvas.getContext("2d");
    if(!ctx) return;
    if(!active) {ctx.setTransform(1,0,0,1,0,0);ctx.clearRect(0,0,width,height);return;}
    prepare(ctx,true);
    ctx.lineWidth=1/view.zoom;
    ctx.strokeStyle="#ffffff";ctx.setLineDash([4/view.zoom,4/view.zoom]);
    if(maskCanvas) {ctx.imageSmoothingEnabled=false;ctx.drawImage(maskCanvas,0,0);}
    if(!freehand && tool!=="gradient" && path.length) {
      ctx.beginPath();
      const start=path[0]!,end=path[path.length-1]!;
      if(tool==="rectangle") ctx.rect(start[0],start[1],end[0]-start[0],end[1]-start[1]);
      else if(tool==="ellipse") ctx.ellipse((start[0]+end[0])/2,(start[1]+end[1])/2,Math.abs(end[0]-start[0])/2,Math.abs(end[1]-start[1])/2,0,0,Math.PI*2);
      else {
        ctx.moveTo(start[0],start[1]);
        for(const point of path) ctx.lineTo(point[0],point[1]);
      }
      ctx.stroke();
    }
    ctx.setLineDash([]);
    if(anchor&&cursor){const marquee=keyboardMarquee(anchor,cursor);ctx.setLineDash([4/view.zoom,4/view.zoom]);ctx.strokeStyle="#ffffff";ctx.strokeRect(marquee.x,marquee.y,marquee.width,marquee.height);ctx.setLineDash([]);}
    if(cursor){ctx.lineWidth=2/view.zoom;ctx.strokeStyle="#ffcc00";ctx.strokeRect(cursor.x,cursor.y,1,1);}
    const draft=tool==="gradient"?gradient.current:null;
    if(draft){
      ctx.lineWidth=1.5/view.zoom;ctx.strokeStyle="#ffcc00";ctx.beginPath();
      ctx.moveTo(draft.start[0],draft.start[1]);ctx.lineTo(draft.end[0],draft.end[1]);ctx.stroke();
      for(const handle of [draft.start,draft.end]){ctx.beginPath();ctx.arc(handle[0],handle[1],5/view.zoom,0,Math.PI*2);ctx.stroke();}
    }
  };
  useEffect(()=>{draw.current(true);},[active,cursor,anchor,maskCanvas,tool,color,target,maskValue,brushSize,brushOpacity,brushHardness,paintTools,viewportVersion,camera.current?.x,camera.current?.y,camera.current?.zoom]);

  const cancel=()=>{sourcePointer.current=null;if(sourcePick&&(sourcePick.layerId!==active?.id||sourcePick.tool!==tool||sourcePick.target!==target||sourcePick.version!==utilityVersion()))setSourcePick(null);gestureGeneration.current=null;epoch.current++;abort.current?.abort();working.current=false;releaseHold(activeHold.current,abandonStream());points.current=[];gradient.current=null;strokeOffset.current=null;pointer.current=null;schedulePaint(true);settleCamera();setProgress(null);flushResends();};
  useEffect(()=>{setSourcePick(null);sourcePointer.current=null;},[active?.id,activeUtility,target]);
  useEffect(()=>{if(pointer.current!==null&&selectedAtPress.current!==null&&selected[0]!==selectedAtPress.current)cancel();},[selectionJson]);
  const run=async(work:(signal:AbortSignal)=>Promise<void>)=>{
    if(!active?.visible || !selectionReady || working.current || submitted.current) {setHint(!active?text?.noLayer??"":!active.visible?text?.hidden??"":text?.stillWorking??"");return;}
    working.current=true;
    const controller=new AbortController(),version=epoch.current;
    abort.current=controller;setProgress(0);setError("");setMessage("");
    try {await work(controller.signal);}
    catch(cause) {if(epoch.current===version && !(cause instanceof DOMException && cause.name==="AbortError")) setError(cause instanceof Error?cause.message:String(cause));}
    finally {if(epoch.current===version){working.current=false;setProgress(null);}}
  };
  const activeNow=useRef(active);
  activeNow.current=active;
  const dispatchEdit=async(action:string,payload:Record<string,unknown>,mayRetry=false):Promise<"stale"|undefined>=>{
    const press=pressOf(payload);
    resends.sent({action,args:payload},style(action));
    submitted.current=true;editing.current+=1;
    try {
      const lifecycle:ActionDispatchLifecycleV1={...(text?{taskTitle:text.taskTitle}:{}),started:()=>{if(mounted.current){setPending(true);setProgress(null);}}};
      const result=await dispatch(action,payload,lifecycle);
      if(!mounted.current)return;
      const kind=result&&typeof result==="object"&&"kind" in result?result.kind:undefined;
      if(kind==="refused"&&press){
        const verdict=resends.refused(press,result as Readonly<{reason?:string;retryable?:boolean;detail?:string}>,style);
        if(verdict==="resend")flushResends();
        else if(verdict!=="unconfirmed"){released.current=null;tellLost(verdict==="lost"?1:0);drop(previews.remove(press));}
      }
      else if(kind==="superseded"){released.current=null;if(press){tellLost(resends.forget(press)?1:0);drop(previews.remove(press));}}
      else if(press&&holding.current?.press===press)hold(press,1500);
      else if(press&&pendingLayers.has(press))expire(press,1500);
      if(kind==="refused"&&mayRetry&&staleSelectionSourceV1(result))return "stale";
      if(kind==="refused") {
        if(result && typeof result==="object" && "detail" in result && result.detail==="interactive-job.cancelled")setMessage(text?.cancelled??"");
        else setError(text?.refused??"");
      }
      else if(kind==="superseded")setError(text?.superseded??"");
      else {setError("");setMessage((kind==="applied"?text?.applied:text?.submitted)??"");}
    } catch(cause) {if(mounted.current){if(!press)setError(cause instanceof Error?cause.message:String(cause));else if(resends.rejected(press,style)){drop(previews.remove(press));tellLost(1);setError(cause instanceof Error?cause.message:String(cause));}else flushResends();}}
    finally {editing.current-=1;submitted.current=editing.current>0;if(mounted.current&&editing.current===0)setPending(false);}
  };
  const gestureMerge=(event:Pick<PointerEvent|KeyboardEvent,"shiftKey"|"altKey"|"ctrlKey"|"metaKey">):SelectionMerge=>{
    const subtract=event.altKey||event.ctrlKey||event.metaKey;
    if(event.shiftKey)return subtract?"intersect":"add";
    return subtract?"subtract":merge;
  };
  const select=async(method:"rectangle"|"ellipse"|"lasso"|"wand"|"all"|"invert"|"none",path:readonly PixelPoint[]=[],mode=merge)=>{
    if(method!=="none"&&!active)return;
    const send=(source:typeof active,mayRetry:boolean)=>dispatchEdit("selectPixels",{layerId:source?.id??"",target,expectedImageKey:source?.imageKey??null,width:source?.width??0,height:source?.height??0,method,mode,path:JSON.stringify(path)},mayRetry);
    if(await send(active,true)!=="stale")return;
    await new Promise<void>(next=>requestAnimationFrame(()=>next()));
    await send(activeNow.current,false);
  };
  const selectAll=()=>{void run(signal=>signal.aborted?Promise.resolve():select("all", [], "replace"));};
  const clearSelection=()=>{if(!submitted.current){cancel();if(pixelSelectionJson)void select("none");}};
  const worldPoint=(event:PointerEvent<HTMLDivElement>):PixelPoint=>{
    const host=container.current,view=camera.current;
    if(!host || !view) throw new Error("No active image");
    const area=box.current??=host.getBoundingClientRect();
    return [view.x+(event.clientX-area.left-area.width/2)/view.zoom,view.y+(event.clientY-area.top-area.height/2)/view.zoom];
  };
  const localPoint=(event:PointerEvent<HTMLDivElement>):PixelPoint=>{
    if(!active) throw new Error("No active image");
    const point=layerPoint(active,...worldPoint(event));
    if(event.pointerType==="pen"&&event.pressure>0)samplePressure.set(point,event.pressure);
    return point;
  };
  const hexColor=(pixel:Uint8Array|readonly number[])=>"#"+[...pixel.slice(0,3)].map(v=>v.toString(16).padStart(2,"0")).join("");
  const samplesComposite=tool==="eyedropper"&&target==="pixels"&&paintTools.eyedropperSampleAll;
  /** 👁️ Takes the colour the composite shows; a transparent place keeps the foreground colour and says so. */
  const pickComposite=([x,y]:PixelPoint)=>{
    const pixel=sampleComposite?.(x,y,paintTools.eyedropperSampleSize);
    if(pixel){setHint("");setColor(hexColor(pixel));}else setHint((composited?.()===false?text?.stillWorking:text?.transparent)??"");
  };
  /** 🪣️ A fill names one point, so it is sent behind whatever is still being applied, like a stroke. */
  const fill=(point:PixelPoint)=>{
    if(!active) return;
    const x=Math.floor(point[0]),y=Math.floor(point[1]);
    if(x>=0&&y>=0&&x<active.width&&y<active.height)void dispatchEdit(tool==="magicEraser"?"magicErase":"fillRegion",{layerId:active.id,x:point[0],y:point[1],press:nextPress()});
  };
  const pick=async(point:PixelPoint,signal:AbortSignal)=>{
    if(!active) return;
    const x=Math.floor(point[0]),y=Math.floor(point[1]);
    if(tool==="wand") {if(!signal.aborted&&x>=0&&y>=0&&x<active.width&&y<active.height)await select("wand",[point]);return;}
    if(tool!=="eyedropper") return;
    const size=paintTools.eyedropperSampleSize,found=await sampleLayer(active,assetsJson,x,y,size,target,signal,p=>setProgress(p*0.2));
    if(!found||signal.aborted) return;
    if(target==="mask") dispatch("setMaskValue",{value:windowCoverage(found.pixels,found.width,found.height,found.x,found.y,size,maskCoverage)!});
    else {
      const sample=windowAverage(found.pixels,found.width,found.height,found.x,found.y,size);
      if(!sample) return;
      if(!found.pixels.some((value,index)=>index%4===3&&value>0)){setHint(text?.transparent??"");return;}
      setHint("");setColor(hexColor(sample));
    }
  };
  const keyboardExtent=active?{width:active.width,height:active.height}:null;
  const keyboardPaint=(event:KeyboardEvent<HTMLDivElement>):boolean=>{
    const straight=isStrokeTool(tool)&&lineKeys.split(",").some(chord=>keyboardEventMatchesChord(event,chord.trim()));
    const activation=event.code==="Space"?"Enter":event.key;
    const selectionActivation=activation==="Enter"&&(tool==="rectangle"||tool==="ellipse"||tool==="lasso");
    if(!straight&&!selectionActivation&&(event.ctrlKey||event.metaKey||event.altKey)) return false;
    if(selectionActivation&&pointer.current!==null){event.preventDefault();event.stopPropagation();return true;}
    const view=camera.current;
    const painting=tool!=="layers"&&tool!=="hand";
    if(painting&&(straight||event.key===" "||event.key==="Enter"))selectPaintTarget();
    if(["+","=","-","0"].includes(event.key)&&view){const next=keyboardCameraStep(view,event.key);if(next){event.preventDefault();moveCamera(next,true);return true;}}
    if(!painting&&view){const next=keyboardCameraStep(view,event.key);if(next){event.preventDefault();moveCamera(next,true);return true;}return false;}
    if(!active||!keyboardExtent) return false;
    if(samplesComposite&&activation==="Enter"){
      event.preventDefault();event.stopPropagation();
      const at=cursor??{x:Math.floor(keyboardExtent.width/2),y:Math.floor(keyboardExtent.height/2)},[a,b,c,d,e,f]=active.matrix as [number,number,number,number,number,number];
      if(!cursor){setCursor(at);setAnnouncement(cursorAnnouncement(locale??"",at,keyboardExtent));}
      if(!event.repeat)pickComposite([a*(at.x+0.5)+c*(at.y+0.5)+e,b*(at.x+0.5)+d*(at.y+0.5)+f]);
      return true;
    }
    const refused=(at:PixelCursor|null):boolean=>{
      const reason:ToolRefusal|null=toolRefusal(tool,active,target,retouchSource.current);
      setHint(reason?text?.[reason]??"":"");
      if(reason&&at)setCursor(at);
      return reason!==null;
    };
    if(usesSource(tool)&&event.key.toLowerCase()==="s"){
      event.preventDefault();event.stopPropagation();
      const at=cursor??{x:Math.floor(keyboardExtent.width/2),y:Math.floor(keyboardExtent.height/2)};
      setSourcePick(null);sourcePointer.current=null;retouchSource.current=setRetouchSource(active.id,[at.x+0.5,at.y+0.5]);
      setCursor(at);setHint("");setAnnouncement(`${text?.sourceSet??""}. ${cursorAnnouncement(locale??"",at,keyboardExtent)}`);schedulePaint(true);return true;
    }
    if(tool==="gradient"){
      const step=gradientKey(gradient.current,activation,event.shiftKey,cursor,keyboardExtent);
      if(!step)return false;
      event.preventDefault();event.stopPropagation();
      if(refused(null)||!ready||(event.repeat&&activation==="Enter"))return true;
      gradient.current=step.draft;
      const handle=step.draft&&(step.outcome==="start"?step.draft.start:step.draft.end);
      if(handle){
        setCursor({x:handle[0],y:handle[1]});
        setAnnouncement(`${step.outcome==="start"?text?.gradientStart:text?.gradientEnd}. ${cursorAnnouncement(locale??"",{x:handle[0],y:handle[1]},keyboardExtent)}`);
      }
      if(step.outcome==="degenerate")setHint(text?.gradientDegenerate??"");
      const args=step.commit&&gradientArgs(active.id,step.commit,paintTools);
      if(args){
        const press=nextPress();setCursor(null);freeze();
        if(drawHeld(press,finishedPaint([],null,step.commit!))){expire(press,5000);paintPending(false);}
        else{heldGradient.current={draft:step.commit!,tools:{...paintTools,gradientStops:paintTools.gradientStops.map(stop=>({...stop}))},opacity:brushOpacity};hold(press,5000);}
        void dispatchEdit("paintGradient",{...args,press});
      }
      schedulePaint(true);return true;
    }
    const origin=cursor??{x:Math.floor(keyboardExtent.width/2),y:Math.floor(keyboardExtent.height/2)};
    const moved=straight?null:stepKeyboardCursor(origin,event.key,keyboardExtent,event.repeat?8:1);
    if(moved){
      event.preventDefault();event.stopPropagation();
      setAnchor(event.shiftKey?(anchor??origin):null);setCursor(moved);
      setAnnouncement(cursorAnnouncement(locale??"",moved,keyboardExtent));return true;
    }
    if(!straight&&activation!=="Enter") return false;
    event.preventDefault();event.stopPropagation();
    if(event.repeat||!ready) return true;
    const at=cursor??origin;
    if(!cursor){setCursor(at);setAnnouncement(cursorAnnouncement(locale??"",at,keyboardExtent));}
    if(isStrokeTool(tool)) {
      if(refused(at)) return true;
      const end=straight?strokeEnds.current.get(strokeKey()):undefined;
      const from=end&&(end[0]!==at.x+0.5||end[1]!==at.y+0.5)?end:null;
      const layerId=active.id,stroke=tool,line=from?keyboardLinePath(from,at):null;
      const path=line?(isRetouchTool(stroke)?[line[0],straightRetouchEnd(line[0],line[1],brushSize)] as const:line):keyboardStrokePath(stroke,at,anchor);
      let offset:readonly [number,number]|null=null;
      let action="paintStroke",payload:Record<string,unknown>={layerId,tool:stroke,xs:path.map(sample=>sample[0]),ys:path.map(sample=>sample[1]),press:nextPress()};
      if(isRetouchTool(stroke)) {
        const source=usesSource(stroke)?alignSource(retouchSource.current!,path[0]):null;
        if(source)retouchSource.current=source;
        offset=source?.offset??null;
        action="retouchStroke";payload={...retouchStrokeArgs(stroke,layerId,path,offset,paintTools),press:nextPress()};
        setAnchor(null);
      }
      strokeEnds.current.set(strokeKey(),path[1]);
      if(from) {
        const press=String(payload.press);
        freeze();
        if(drawHeld(press,finishedPaint(path,offset,null))){expire(press,5000);paintPending(false);}
      }
      void dispatchEdit(action,payload);
      return true;
    }
    if((tool==="bucket"||tool==="magicEraser")&&refused(at)) return true;
    if(tool==="bucket"||tool==="magicEraser") {fill([at.x+0.5,at.y+0.5]);return true;}
    if(tool==="wand"||tool==="eyedropper") {void run(signal=>pick([at.x+0.5,at.y+0.5],signal));return true;}
    if(tool==="rectangle"||tool==="ellipse"||tool==="lasso") {
      const box=keyboardMarquee(anchor??at,at),method=tool==="ellipse"?"ellipse":"rectangle";
      setAnchor(null);
      void run(async signal=>{
        if(!signal.aborted)await select(method,[[box.x,box.y],[box.x+box.width,box.y+box.height]],gestureMerge(event));
      });
    }
    return true;
  };
  useEffect(()=>{
    const held=(event:globalThis.KeyboardEvent)=>{shiftHeld.current=event.shiftKey;placeGuides();};
    const released=()=>{shiftHeld.current=false;placeGuides();};
    window.addEventListener("keydown",held);window.addEventListener("keyup",held);window.addEventListener("blur",released);
    return ()=>{window.removeEventListener("keydown",held);window.removeEventListener("keyup",held);window.removeEventListener("blur",released);};
  });
  const down=(event:PointerEvent<HTMLDivElement>)=>{
    if(event.button!==0 && event.button!==1) return;
    if(spaceTap.current)spaceTap.current.claimed=true;
    event.stopPropagation();event.preventDefault();event.currentTarget.focus();try{event.currentTarget.setPointerCapture(event.pointerId);}catch(cause){if(!(cause instanceof DOMException))throw cause;}
    if(navigation.pointers.length===0){gestureGeneration.current=utilityVersion();box.current=null;}
    const verdict=navigation.down({pointerId:event.pointerId,x:event.clientX,y:event.clientY});
    if(verdict.kind==="pinchBegin") {cancel();gestureGeneration.current=utilityVersion();pan.current=null;return;}
    if(verdict.kind!=="single") return;
    if(event.button===1 || tool==="hand" || space.current) {cancel();gestureGeneration.current=utilityVersion();pan.current=[event.clientX,event.clientY];return;}
    if(samplesComposite&&event.button===0){pickComposite(worldPoint(event));return;}
    setHint(active?"":text?.noLayer??"");
    if(!active) return;
    if(!ready||releasedStream.current) {setHint(active.visible?text?.stillWorking??"":text?.hidden??"");return;}
    if(sourcePick&&(sourcePick.layerId!==active.id||sourcePick.tool!==tool||sourcePick.target!==target||sourcePick.version!==utilityVersion())){setSourcePick(null);sourcePointer.current=null;return;}
    selectPaintTarget();
    if(usesSource(tool)&&event.altKey) {
      try {setSourcePick(null);sourcePointer.current=null;retouchSource.current=setRetouchSource(active.id,localPoint(event));setAnnouncement(text?.sourceSet??"");schedulePaint(true);} catch(cause) {setError(String(cause));}
      return;
    }
    if(sourcePick&&sourcePick.layerId===active.id&&sourcePick.tool===tool&&sourcePick.target===target&&sourcePick.version===utilityVersion()){sourcePointer.current={...sourcePick,pointerId:event.pointerId};return;}
    const refusal=toolRefusal(tool,active,target,retouchSource.current);
    if(refusal) {setHint(text?.[refusal]??"");return;}
    if(pointer.current!==null) {cancel();return;}
    pointer.current=event.pointerId;selectedAtPress.current=selected[0]??null;
    if(isStrokeTool(tool)&&gestureRoot){const held=Promise.withResolvers<void>();activeHold.current=held;heldStrokes.current.add(held);}
    try {
      const pressed=localPoint(event),from=event.shiftKey&&isStrokeTool(tool)?strokeEnds.current.get(strokeKey()):undefined;
      const point=from&&isRetouchTool(tool)?straightRetouchEnd(from,pressed,brushSize) as PixelPoint:pressed;
      const start:PixelPoint|null=from?[from[0],from[1]]:null,held=samplePressure.get(pressed);
      if(start&&held!==undefined)samplePressure.set(start,held);
      freeze();stopSettling();if(live.current||retouched.current)clearLive();settled.current=0;points.current=start?[start,point]:[point];strokePath.current=[...points.current];schedulePaint(true);
      if(usesSource(tool)){const aligned=alignSource(retouchSource.current!,points.current[0]!);retouchSource.current=aligned;strokeOffset.current=aligned.offset;}
      if(tool==="gradient")gradient.current={start:point,end:point,stage:"drag"};else extendLive(point);
      if(tool==="brush"||tool==="eraser"||tool==="pencil")streamed.current={gesture:nextPress(),sent:0,layerId:active.id,tool,pending:0,inflight:new Set(),failed:false,cancelled:false};
      if(["wand","bucket","magicEraser","eyedropper"].includes(tool)) {pointer.current=null;points.current=[];if(tool==="bucket"||tool==="magicEraser")fill(point);else void run(signal=>pick(point,signal));}
    } catch(cause) {setError(String(cause));cancel();}
  };
  const move=(event:PointerEvent<HTMLDivElement>)=>{
    if(gestureGeneration.current!==null&&utilityVersion()!==gestureGeneration.current){for(const tracked of [...navigation.pointers])navigation.up(tracked.pointerId);pan.current=null;cancel();return;}
    if(isStrokeTool(tool)&&active) {
      try {hover.current=localPoint(event);shiftHeld.current=event.shiftKey;placeGuides();} catch(cause) {setError(String(cause));}
    }
    const verdict=navigation.move({pointerId:event.pointerId,x:event.clientX,y:event.clientY});
    if(verdict.kind==="pinch") {
      const area=box.current??=container.current?.getBoundingClientRect()??null;
      if(area && camera.current) {
        const step={...verdict.step,centroidX:verdict.step.centroidX-area.left,centroidY:verdict.step.centroidY-area.top};
        moveCamera(canvasPinchCamera(camera.current,step,area.width,area.height),false);
      }
      return;
    }
    if(verdict.kind!=="single") return;
    if(pan.current && camera.current) {
      const view=camera.current;
      moveCamera({...view,x:view.x-(event.clientX-pan.current[0])/view.zoom,y:view.y-(event.clientY-pan.current[1])/view.zoom},false);
      pan.current=[event.clientX,event.clientY];return;
    }
    if(pointer.current!==event.pointerId) return;
    try {
      const point=localPoint(event),last=points.current[points.current.length-1]!;
      if(Math.hypot(point[0]-last[0],point[1]-last[1])<0.5) return;
      if(gradient.current) {gradient.current={...gradient.current,end:point};points.current=[points.current[0]!,point];schedulePaint(true);return;}
      const open=streamed.current;
      const rolled=open?rolloverStroke(points.current,open.sent):null;
      if(open&&rolled){
        points.current=rolled.points as PixelPoint[];open.sent=rolled.sent;
        stream({layerId:open.layerId,tool:open.tool,xs:rolled.batch.map(sample=>sample[0]),ys:rolled.batch.map(sample=>sample[1]),...pressureArgs(rolled.batch as PixelPoint[]),phase:"stream",press:open.gesture});
      } else if(!open) {
        const limit=isRetouchTool(tool)?"ok":strokeLimitState(points.current.length);
        if(limit==="full") {setError(text?.strokeLimit??"");return;}
        if(limit==="warn") setMessage(text?.strokeNearing??"");
      }
      points.current.push(point);strokePath.current.push(point);
      if(isRetouchTool(tool)&&!makeRoom()){points.current.pop();strokePath.current.pop();setHint(text?.retouchLimit??"");finishStroke(event.currentTarget,event.pointerId);return;}
      extendLive(point);schedulePaint(false);
      if(open&&points.current.length-open.sent>=STROKE_STREAM_BATCH){
        const batch=points.current.slice(open.sent);open.sent=points.current.length;
        stream({layerId:open.layerId,tool:open.tool,xs:batch.map(point=>point[0]),ys:batch.map(point=>point[1]),...pressureArgs(batch),phase:"stream",press:open.gesture});
      }
    } catch(cause) {setError(String(cause));cancel();}
  };
  const up=(event:PointerEvent<HTMLDivElement>)=>{
    if(gestureGeneration.current!==null&&utilityVersion()!==gestureGeneration.current){for(const tracked of [...navigation.pointers])navigation.up(tracked.pointerId);pan.current=null;cancel();return;}
    gestureGeneration.current=null;
    modifiers.current=event;
    const verdict=navigation.up(event.pointerId);
    if(verdict.kind!=="single" || pan.current) {pan.current=null;cancel();return;}
    const sourcePress=sourcePointer.current;sourcePointer.current=null;
    if(sourcePress&&sourcePress.pointerId===event.pointerId&&active?.id===sourcePress.layerId&&sourcePress.tool===tool&&sourcePress.target===target&&sourcePress.version===utilityVersion()){
      try{retouchSource.current=setRetouchSource(active.id,localPoint(event));setSourcePick(null);setHint("");setAnnouncement(text?.sourceSet??"");schedulePaint(true);}catch(cause){setError(String(cause));}
      return;
    }
    if(pointer.current!==event.pointerId || !active) return;
    const path=points.current;
    try {
      if(isRetouchTool(tool)){points.current.push(localPoint(event));if(!makeRoom())points.current.pop();}
      else if(path.length<STROKE_POINT_CAP){const last=localPoint(event);path.push(last);strokePath.current.push(last);}
    } catch(cause) {setError(String(cause));cancel();return;}
    finishStroke(event.currentTarget,event.pointerId);
  };
  /** 🏁️ Ends the gesture in flight as its edit. */
  const finishStroke=(surface:HTMLDivElement,pointerId:number)=>{
    if(!active)return;
    if(active.locked&&isStrokeTool(tool)){cancel();if(surface.hasPointerCapture(pointerId))surface.releasePointerCapture(pointerId);setHint(text?.locked??"");return;}
    const path=points.current;
    const strokeHold=activeHold.current;activeHold.current=null;
    const open=streamed.current;streamed.current=null;
    const draft=gradient.current,offset=strokeOffset.current;gradient.current=null;strokeOffset.current=null;
    const press=open?.gesture??nextPress();
    const drawn=isStrokeTool(tool)&&path.length>0&&drawHeld(press,finishedPaint(isRetouchTool(tool)?path:strokePath.current,offset,null));
    if(drawn){expire(press,5000);handover.current=true;paintPending(false);}
    else if(isStrokeTool(tool)&&path.length&&(live.current||retouched.current)){
      released.current=retouched.current?.preview.pixels.slice()??null;
      if(released.current&&exact.current&&active)exact.current={...exact.current,image:{width:active.width,height:active.height,pixels:released.current}};
      hold(press,5000,path.slice());
    }
    points.current=[];pointer.current=null;schedulePaint(true);
    flushResends();
    if(surface.hasPointerCapture(pointerId)) surface.releasePointerCapture(pointerId);
    if(!path.length){releaseHold(strokeHold);return;}
    const start=path[0]!,end=path[path.length-1]!;
    if(isStrokeTool(tool)&&!active.locked)strokeEnds.current.set(strokeKey(),end);
    if(tool==="gradient") {
      const args=draft&&gradientArgs(active.id,{...draft,end},paintTools);
      if(args){
        if(drawHeld(press,finishedPaint(path,null,{...draft!,end}))){expire(press,5000);paintPending(false);}
        else{heldGradient.current=draft&&{draft:{...draft,end},tools:{...paintTools,gradientStops:paintTools.gradientStops.map(stop=>({...stop}))},opacity:brushOpacity};hold(press,5000);}
        if(!active.locked)void dispatchEdit("paintGradient",{...args,press});
      }
      return;
    }
    if(isRetouchTool(tool)) {
      const args=retouchStrokeArgs(tool,active.id,path,offset,paintTools);
      if(!active.locked)releaseHold(strokeHold,dispatchEdit("retouchStroke",{...args,press}));else releaseHold(strokeHold);
      return;
    }
    if(tool==="brush"||tool==="eraser"||tool==="pencil") {
      const rest=open&&open.sent>0?path.slice(open.sent):path;
      const payload={layerId:open?.layerId??active.id,tool,xs:rest.map(point=>point[0]),ys:rest.map(point=>point[1]),...pressureArgs(rest),...(open&&open.sent>0?{phase:"commit"}:{}),press};
      const finish=()=>{
        if(releasedStream.current===open)releasedStream.current=null;
        if(!mounted.current||open?.cancelled){releaseHold(strokeHold);return;}
        if(open?.failed){const aborted=stream({layerId:open.layerId,tool:open.tool,xs:[],ys:[],phase:"abort",reason:"captureLost",press});released.current=null;drop(previews.remove(press));setError(text?.refused??"");releaseHold(strokeHold,aborted);return;}
        if(!active.locked)releaseHold(strokeHold,dispatchEdit("paintStroke",payload));else releaseHold(strokeHold);
      };
      if(open&&open.pending>0){releasedStream.current=open;open.finish=finish;}else finish();
      return;
    }
    const merge=gestureMerge(modifiers.current);
    void run(async signal=>{
      if(tool==="rectangle" || tool==="ellipse" || tool==="lasso") {
        if(signal.aborted) return;
        if(tool==="lasso" && path.length<3) return;
        const release=tool==="lasso"?"select":marqueeReleaseV1(start,end,camera.current?.zoom??1,merge,Boolean(pixelSelectionJson));
        if(release==="ignore") return;
        if(release==="deselect") {await select("none");return;}
        await select(tool,tool==="lasso"?path:[start,end],merge);
      }
    });
  };
  if(!text) return null;
  return <>
    <canvas ref={pendingCanvas} width={0} height={0} data-pending-strokes="" aria-hidden="true" className="pointer-events-none absolute left-0 top-0 z-30 origin-top-left" />
    <canvas ref={overlay} hidden={suspended} aria-hidden="true" className="pointer-events-none absolute inset-0 z-30" />
    <canvas ref={strokeLayer} hidden={suspended} aria-hidden="true" className="pointer-events-none absolute inset-0 z-30" />
    <div ref={heldLayer} data-held-previews="" style={{display:"contents"}} />
    <canvas ref={liveCanvas} data-live-stroke="" aria-hidden="true" className="pointer-events-none absolute left-0 top-0 z-30 origin-top-left" />
    <canvas ref={regionCanvas} data-live-region="" aria-hidden="true" className="pointer-events-none absolute left-0 top-0 z-30 origin-top-left" />
    {stack?.above.map(layer=><canvas key={layer.id} data-live-above="" aria-hidden="true" className="pointer-events-none absolute left-0 top-0 z-30 origin-top-left" style={{opacity:layer.opacity,mixBlendMode:layer.blend as never}} ref={element=>{
      const image=exact.current?.above.get(layer.id);
      if(!element){aboveCanvases.current.delete(layer.id);return;}
      if(aboveCanvases.current.get(layer.id)===element||!image)return;
      aboveCanvases.current.set(layer.id,element);element.width=image.width;element.height=image.height;
      const context=element.getContext("2d");
      if(context){const data=context.createImageData(image.width,image.height);data.data.set(image.pixels);context.putImageData(data,0,0);}
      schedulePaint(true);
    }}/>)}
    {!suspended && <>
    <svg aria-hidden="true" className="pointer-events-none absolute inset-0 z-30 h-full w-full overflow-hidden">
      <g ref={guides} fill="none" stroke="#ffcc00" strokeWidth={1.5}>
        <circle ref={brushOutline} data-brush-cursor="" vectorEffect="non-scaling-stroke" style={{display:"none"}} />
        <path ref={sourceCross} data-source-cursor="" vectorEffect="non-scaling-stroke" style={{display:"none"}} />
        <path ref={lineGuide} data-line-preview="" vectorEffect="non-scaling-stroke" style={{display:"none"}} />
      </g>
    </svg>
    <div data-pixel-editing="" data-pixel-selection={mask&&source&&"spans" in source&&source.spans.length>0?"ready":undefined} tabIndex={0} role="application" aria-label={text.imageEditor} aria-description={text.keyboard.replace("{line}",formatKeybindingShortcut(lineKeys))} {...sharedBorderlessBoxProps} className={"absolute inset-0 z-30 touch-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"+(tool==="layers"?" pointer-events-none":"")}
      onPointerDown={down} onPointerMove={move} onPointerLeave={()=>{hover.current=null;placeGuides();}} onPointerUp={up} onPointerCancel={event=>{navigation.up(event.pointerId);pan.current=null;cancel();}} onLostPointerCapture={()=>{if(pointer.current!==null||sourcePointer.current!==null)cancel();}} onWheel={onWheel}
      onBlur={()=>{space.current=false;spaceTap.current=null;pan.current=null;settleCamera();for(const tracked of [...navigation.pointers])navigation.up(tracked.pointerId);if(pointer.current!==null||sourcePointer.current!==null)cancel();else if(gradient.current){gradient.current=null;schedulePaint(true);}}}
      onKeyUp={event=>{if(event.code==="Space"){event.preventDefault();space.current=false;const tap=spaceTap.current;spaceTap.current=null;if(tap&&!tap.claimed&&tap.utility===activeUtility&&tap.layer===active?.id&&tap.target===target&&tap.version===utilityVersion())keyboardPaint(event);}}}
      onKeyDown={event=>{
        if(tool==="gradient"&&pointer.current!==null&&!event.ctrlKey&&!event.metaKey&&!event.altKey&&(event.code==="Space"||event.key==="Enter"||["ArrowLeft","ArrowRight","ArrowUp","ArrowDown"].includes(event.key))){event.preventDefault();event.stopPropagation();return;}
        if(event.code==="Space"&&!event.ctrlKey&&!event.metaKey&&!event.altKey){event.preventDefault();if(!event.repeat&&!space.current){space.current=true;spaceTap.current=tool!=="layers"&&tool!=="hand"?{claimed:false,utility:activeUtility,layer:active?.id,target,version:utilityVersion()}:null;}return;}
        if(keyboardPaint(event)) return;
        if(event.code==="Space"){event.preventDefault();space.current=true;}
        if(!event.ctrlKey&&!event.metaKey&&!event.altKey) {
          if(event.key==="["||event.key==="]"){event.preventDefault();dispatch("setBrushSize",{value:Math.max(1,Math.min(2048,brushSize+(event.key==="["?-1:1)))});}
        }
        if(event.key==="Escape"){event.preventDefault();spaceTap.current=null;setAnchor(null);if(sourcePick){sourcePointer.current=null;setSourcePick(null);setAnnouncement(text.cancelled);}else if(working.current||pointer.current!==null)cancel();else if(gradient.current){gradient.current=null;setCursor(null);setAnnouncement(text.cancelled);schedulePaint(true);}else clearSelection();}
        if((event.ctrlKey||event.metaKey)&&event.key.toLowerCase()==="a"&&active){event.preventDefault();event.stopPropagation();selectAll();}
        if((event.ctrlKey||event.metaKey)&&event.key.toLowerCase()==="d"){event.preventDefault();event.stopPropagation();clearSelection();}
        if(event.key==="Delete"||event.key==="Backspace"){
          if(pointer.current!==null||releasedStream.current!==null||heldStrokes.current.size>0||working.current||submitted.current||!selectionReady){
            event.preventDefault();event.stopPropagation();setHint(text.stillWorking);
          }else if(hint===text.stillWorking)setHint("");
        }
      }}/>
    {usesSource(tool)&&<SharedBorderRow orientation="vertical" className="absolute right-0 top-0 z-40 bg-background text-foreground"><button type="button" data-shared-border-cell="" {...sharedBorderlessBoxProps} data-surface-control="" aria-pressed={!!sourcePick} disabled={!ready} className="min-h-11 px-single focus-visible:outline-2 focus-visible:outline-ring" onClick={()=>{sourcePointer.current=null;setSourcePick(sourcePick?null:active?{layerId:active.id,tool,target,version:utilityVersion()}:null);setHint("");setAnnouncement("");}} onKeyDown={event=>{if(event.key==="Escape"&&sourcePick){event.preventDefault();event.stopPropagation();sourcePointer.current=null;setSourcePick(null);setAnnouncement(text.cancelled);}}}>{text.chooseSource}</button>{sourcePick&&<p data-shared-border-cell="" role="status" className="pointer-events-none m-0 px-single text-sm">{text.sourcePicking}</p>}</SharedBorderRow>}
    <p role="status" aria-live="polite" className="sr-only">{announcement}</p>
    {pending && <p role="status" className="pointer-events-none absolute bottom-0 left-0 z-40 text-xs">{text.pending}</p>}
    {!pending && (progress!==null || restoreProgress!==null) && (
      <progress aria-label={text.busy} className="pointer-events-none absolute bottom-0 left-0 z-40" max={1} value={progress??restoreProgress??0} />
    )}
    {message && <p role="status" className="sr-only">{message}</p>}
    {noLayer && <Paint2dNoPixelLayer notice={noLayer} onAdd={()=>{setHint("");void dispatch("addLayer",{kind:"pixel"});}}/>}
    {hint && hint!==text?.noLayer && <p role="status" className="pointer-events-none absolute bottom-0 left-0 z-40 text-xs">{hint}</p>}
    {error && <p role="alert" className="pointer-events-none absolute bottom-0 left-0 z-40 text-xs text-destructive">{text.error}: {error}</p>}
    </>}
  </>;
}
