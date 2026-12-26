X='✍️editing/🟦️.tsx'
s=open(X,encoding='utf-8').read()
def edit(old,new):
    global s
    assert s.count(old)==1,(old[:70],s.count(old)); s=s.replace(old,new)
def block(start,end,new):
    global s
    a=s.index(start); b=s.index(end,a); s=s[:a]+new+s[b:]
edit('paintSmudgePreview,','fitPoints,RETOUCH_POINT_CAP,')
edit('import {LiveStroke,type LiveInk} from "./🖌️live-stroke/🟦️.ts";\n','''import {LiveStroke} from "./🖌️live-stroke/🟦️.ts";
import {previewStack,type PreviewStack} from "./🖌️live-stroke/🪟️layers/🟦️.ts";
import {LiveRetouch,type Retouch} from "../../../../../../../../🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts";
import {decodeImageSource} from "../../../../../../../../🔨️modules/🔲️pixels/🖼️image/📥️decode/🟦️.ts";
import {documentCanvas,type TransformPreview} from "./🔄️transform/🟦️.ts";
''')
edit('/** 🎨️ The bytes of a preview colour','''type ExactImage={width:number;height:number;pixels:Uint8Array};
/** 🔬️ The exact straight-alpha samples of one scene asset; a browser canvas would round translucent pixels. */
async function exactImage(asset:{mime?:string;data:string},signal:AbortSignal):Promise<ExactImage> {
  const image=await decodeImageSource({mime:asset.mime??"image/png",data:asset.data,maxSourceBytes:asset.data.length,maxBytes:asset.data.length,maxPixels:16777216,maxChunks:1048576},{signal,workBudget:262144,workGrant:{maximumItems:262144,maximumCopyBytes:536870912,maximumCapacityBytes:536870912,maximumReleaseBytes:0,maximumDepth:1}});
  return {width:image.width,height:image.height,pixels:image.pixels};
}

/** 🎨️ The bytes of a preview colour''')
edit('camera,container,dispatch,onWheel,onCameraChange}:{','camera,container,dispatch,onWheel,onCameraChange,onPreview,composited}:{')
edit('''  onCameraChange:(camera:CanvasCamera,ended:boolean)=>void;
''','''  onCameraChange:(camera:CanvasCamera,ended:boolean)=>void;
  /** 🙈️ Takes layers out of the composite underneath while a retouch preview shows them itself. */
  onPreview?:(preview:TransformPreview)=>void;
  /** ⏳️ Whether the composite underneath shows the current document. */
  composited?:()=>boolean;
''')
edit('''  const live=useRef<{stroke:LiveStroke;pixels:ImageData}|null>(null);
  const sourcePixels=useRef<Uint8ClampedArray|null>(null);
''','''  const live=useRef<{stroke:LiveStroke;pixels:ImageData}|null>(null);
  const exact=useRef<{data:string;image:ExactImage;above:Map<string,ExactImage>}|null>(null);
  const retouched=useRef<{preview:LiveRetouch;original:Uint8Array;pixels:ImageData;stack:PreviewStack|null;dirty:{left:number;top:number;right:number;bottom:number}|null}|null>(null);
  const [stack,setStack]=useState<PreviewStack|null>(null);
  const aboveCanvases=useRef(new Map<string,HTMLCanvasElement>());
  const settling=useRef<number|null>(null);
''')
block('  const dropLive=()=>{','  const schedulePaint=', '') if False else None
block('  const dropLive=()=>{','  const moveCamera=','''  const clearLive=()=>{
    const canvas=liveCanvas.current;
    if(canvas){canvas.getContext("2d")?.clearRect(0,0,canvas.width,canvas.height);canvas.style.opacity="";canvas.style.mixBlendMode="";}
    live.current=null;retouched.current=null;setStack(null);
  };
  const stopSettling=()=>{if(settling.current!==null){cancelAnimationFrame(settling.current);settling.current=null;clearLive();}};
  const dropLive=()=>{
    if(settling.current!==null)return;
    const shown=retouched.current?.stack;
    if(!shown){if(live.current||retouched.current)clearLive();return;}
    onPreview?.({hidden:[],punched:null});
    const wait=()=>{if(composited?.()===false)settling.current=requestAnimationFrame(wait);else{settling.current=null;clearLive();}};
    wait();
  };
''')
edit('''  const extendLive=(point:PixelPoint)=>{
    if(live.current){live.current.stroke.extend(point);return;}
    if(!active||!isStrokeTool(tool)||tool==="smudge")return;''','''  const feedRetouch=(point:PixelPoint)=>{
    const state=retouched.current;
    if(!state||!active)return;
    const rect=state.preview.extend([Math.round(point[0]*16),Math.round(point[1]*16)]);
    if(rect)showRetouched(rect);
  };
  const showRetouched=(rect:{x:number;y:number;width:number;height:number})=>{
    const state=retouched.current!,width=active!.width,out=state.pixels.data,next=state.preview.pixels;
    for(let y=rect.y;y<rect.y+rect.height;y++)for(let at=(y*width+rect.x)*4,end=at+rect.width*4;at<end;at+=4){
      const same=!state.stack&&next[at]===state.original[at]&&next[at+1]===state.original[at+1]&&next[at+2]===state.original[at+2]&&next[at+3]===state.original[at+3];
      out[at]=next[at]!;out[at+1]=next[at+1]!;out[at+2]=next[at+2]!;out[at+3]=same?0:next[at+3]!;
    }
    const dirty=state.dirty;
    state.dirty={left:Math.min(dirty?.left??rect.x,rect.x),top:Math.min(dirty?.top??rect.y,rect.y),right:Math.max(dirty?.right??0,rect.x+rect.width),bottom:Math.max(dirty?.bottom??0,rect.y+rect.height)};
  };
  const beginRetouch=()=>{
    const canvas=sizeLive(),context=canvas?.getContext("2d"),ready=exact.current;
    if(!context||!active||!ready||!isRetouchTool(tool)||ready.image.width!==active.width||ready.image.height!==active.height)return;
    const offset=strokeOffset.current??[0,0],byte=(value:number)=>Math.round(Math.max(0,Math.min(1,value))*255);
    const retouch:Retouch=tool==="clone"||tool==="heal"?{kind:tool,offset:[offset[0],offset[1]]}:tool==="smudge"?{kind:tool}:{kind:tool,range:paintTools.tonalRange};
    const preview=new LiveRetouch(retouch,{size:Math.max(16,Math.min(16384,Math.round(brushSize*16))),hardness:byte(brushHardness),strength:byte(brushOpacity)},{width:active.width,height:active.height},ready.image.pixels,mask);
    const rebuilt=onPreview?previewStack(documentJson,active.id):null,shown=rebuilt&&rebuilt.above.every(layer=>ready.above.has(layer.id))?rebuilt:null;
    const pixels=context.createImageData(active.width,active.height);
    context.clearRect(0,0,active.width,active.height);
    canvas!.style.opacity=shown?String(shown.opacity):"";canvas!.style.mixBlendMode=shown?shown.blend:"";
    if(shown){pixels.data.set(preview.pixels);context.putImageData(pixels,0,0);}
    retouched.current={preview,original:ready.image.pixels,pixels,stack:shown,dirty:null};
    if(shown){setStack(shown);onPreview!({hidden:shown.hidden,punched:null});}
    for(const known of points.current)feedRetouch(known);
  };
  /** 🪢️ Keeps a retouch path within what one action carries, repainting the preview from the fitted samples. */
  const fitRetouch=()=>{
    if(!isRetouchTool(tool)||points.current.length<RETOUCH_POINT_CAP)return;
    points.current=fitPoints(points.current,RETOUCH_POINT_CAP*3/4) as PixelPoint[];
    const rect=retouched.current?.preview.reset();
    if(rect)showRetouched(rect);
    for(const known of points.current)feedRetouch(known);
  };
  const extendLive=(point:PixelPoint)=>{
    if(isRetouchTool(tool)){if(retouched.current)feedRetouch(point);else beginRetouch();return;}
    if(live.current){live.current.stroke.extend(point);return;}
    if(!active||!isStrokeTool(tool))return;''')
block('    let ink:LiveInk;\n','    const pixels=context.createImageData(active.width,active.height);\n','')
edit('opacity:style.opacity,law:isRetouchTool(tool)?"retouch":"paint",ink,selection:mask},pixels.data);','opacity:style.opacity,ink:style.paint==="checker"?{kind:"checker"}:{kind:"color",color:previewColor(style.color)},selection:mask},pixels.data);')
block('    canvas.style.transform=guideGeometry(active.matrix,view,area);\n','  draw.current=(all:boolean)=>{','''    const page=documentCanvas(documentJson);
    const place=(element:HTMLCanvasElement,matrix:readonly number[])=>{
      element.style.transform=guideGeometry(matrix,view,area);
      element.style.imageRendering=view.zoom*Math.hypot(matrix[0]!,matrix[1]!)>=1?"pixelated":"auto";
      const [a,b,c,d,e,f]=matrix as [number,number,number,number,number,number],determinant=a*d-b*c;
      element.style.clipPath=page&&determinant?"polygon("+[[page.x,page.y],[page.x+page.width,page.y],[page.x+page.width,page.y+page.height],[page.x,page.y+page.height]].map(([x,y])=>`${(d*(x!-e)-c*(y!-f))/determinant}px ${(a*(y!-f)-b*(x!-e))/determinant}px`).join(",")+")":"";
    };
    place(canvas,active.matrix);
    for(const layer of layers){const element=aboveCanvases.current.get(layer.id);if(element)place(element,layer.matrix);}
    if(!points.current.length){dropLive();return;}
    if(!live.current&&!retouched.current)extendLive(points.current[points.current.length-1]!);
    const changed=live.current?.stroke.takeChanged();
    if(changed)canvas.getContext("2d")?.putImageData(live.current!.pixels,0,0,changed.x,changed.y,changed.width,changed.height);
    const state=retouched.current,dirty=state?.dirty;
    if(state&&dirty){canvas.getContext("2d")?.putImageData(state.pixels,0,0,dirty.left,dirty.top,dirty.right-dirty.left,dirty.bottom-dirty.top);state.dirty=null;}
  };
''')
# smudge canvas drawing goes
block('      if(tool==="smudge" && path.length) {\n','      if(tool==="gradient") {\n','')
# prepared exact samples replace the bitmap source
block('  const sampled=usesSource(tool)||tool==="smudge";\n','  const placeGuides=','''  const sampled=isRetouchTool(tool)&&target==="pixels";
  const sourceData=sampled&&active?.imageKey?parsePaint2dAssets(assetsJson)[active.imageKey]?.data:undefined;
  const rebuilt=sampled&&active?previewStack(documentJson,active.id):null;
  const aboveData=rebuilt?.above.map(layer=>parsePaint2dAssets(assetsJson)[layer.imageKey]?.data??"").join();
  useEffect(()=>{
    if(!sourceData||exact.current?.data===sourceData+aboveData)return;
    const controller=new AbortController(),assets=parsePaint2dAssets(assetsJson),asset=assets[active!.imageKey!]!;
    exact.current=null;
    void (async()=>{
      const image=await exactImage(asset,controller.signal),above=new Map<string,ExactImage>();
      for(const layer of rebuilt?.above??[]){const other=assets[layer.imageKey];if(other)above.set(layer.id,await exactImage(other,controller.signal));}
      if(controller.signal.aborted)return;
      exact.current={data:sourceData+aboveData,image,above};schedulePaint(true);
    })().catch(cause=>{if(!controller.signal.aborted)setError(cause instanceof Error?cause.message:String(cause));});
    return ()=>controller.abort();
  },[sourceData,aboveData]);
  useEffect(()=>{if(retouched.current?.stack&&settling.current===null)onPreview?.({hidden:retouched.current.stack.hidden,punched:null});},[documentJson]);
  useEffect(()=>()=>{if(settling.current!==null)cancelAnimationFrame(settling.current);if(retouched.current?.stack)onPreview?.({hidden:[],punched:null});},[]);
''')
# pointer handling
edit('const point=localPoint(event);points.current=[point];dropLive();schedulePaint(true);','const point=localPoint(event);stopSettling();if(live.current||retouched.current)clearLive();points.current=[point];schedulePaint(true);')
edit('points.current.push(point);extendLive(point);schedulePaint(false);','points.current.push(point);extendLive(point);fitRetouch();schedulePaint(false);')
edit('      const args=retouchStrokeArgs(tool,active.id,path,offset,paintTools);\n','      const args=retouchStrokeArgs(tool,active.id,fitPoints(path,RETOUCH_POINT_CAP),offset,paintTools);\n')
# above canvases
edit('''    <canvas ref={liveCanvas} data-live-stroke="" aria-hidden="true" className="pointer-events-none absolute left-0 top-0 z-30 origin-top-left" />
''','''    <canvas ref={liveCanvas} data-live-stroke="" aria-hidden="true" className="pointer-events-none absolute left-0 top-0 z-30 origin-top-left" />
    {stack?.above.map(layer=><canvas key={layer.id} data-live-above="" aria-hidden="true" className="pointer-events-none absolute left-0 top-0 z-30 origin-top-left" style={{opacity:layer.opacity,mixBlendMode:layer.blend as never}} ref={element=>{
      const image=exact.current?.above.get(layer.id);
      if(!element){aboveCanvases.current.delete(layer.id);return;}
      if(aboveCanvases.current.get(layer.id)===element||!image)return;
      aboveCanvases.current.set(layer.id,element);element.width=image.width;element.height=image.height;
      const context=element.getContext("2d");
      if(context){const data=context.createImageData(image.width,image.height);data.data.set(image.pixels);context.putImageData(data,0,0);}
      schedulePaint(true);
    }}/>)}
''')
open(X,'w',encoding='utf-8').write(s)

H='🟦️.tsx'
s=open(H,encoding='utf-8').read()
edit('''  const showPreview = useTransformPreview(sessionRef, scene.documentSyncJson, documentSyncRef);
''','''  const showPreview = useTransformPreview(sessionRef, scene.documentSyncJson, documentSyncRef);
  const showRetouchPreview = useTransformPreview(sessionRef, scene.documentSyncJson, documentSyncRef);
  const composited = useCallback(() => !sessionRef.current || (JSON.parse(sessionRef.current.renderProgressJson()) as { pending: boolean }).pending === false, []);
''')
edit('onCameraChange={(next,ended)=>{previewCamera(next);if(ended)dispatchCamera();}} />}','onCameraChange={(next,ended)=>{previewCamera(next);if(ended)dispatchCamera();}} onPreview={showRetouchPreview} composited={composited} />}')
open(H,'w',encoding='utf-8').write(s)

T='✍️editing/🖌️tools/🟦️.ts'
s=open(T,encoding='utf-8').read()
a=s.index('/** 🫳️ Draws the smudge drag'); b=s.index('/** ⭕️ The brush outline and source cross'); s=s[:a]+s[b:]
open(T,'w',encoding='utf-8').write(s)
