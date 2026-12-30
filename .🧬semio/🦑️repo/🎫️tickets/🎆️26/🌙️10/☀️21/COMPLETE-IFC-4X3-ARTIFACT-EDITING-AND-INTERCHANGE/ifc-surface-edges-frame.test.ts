import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {appFile,surfaceEdgesAppSource} from "./ifc-surface-edges-overlay.ts";
const base=readFileSync(appFile,"utf8"),source=process.env.IFC_SURFACE_EDGES_OVERLAY==="1"?surfaceEdgesAppSource(base):base;
function section(start:string,end:string){const a=source.indexOf(start),b=source.indexOf(end,a);if(a<0||b<0)throw Error("missing "+start);return source.slice(a,b);}
const functions=section("function frameInput(","function sectionFocusOffset")+section("surfaceEdgesToggle.onclick", "wireframeToggle.onclick")+section("function showFrameProgress(","async function operate(");
const setup=`
let protectNextFrame=false,now=0,id=0,frame=0,pendingFrame,rendered,measuring=true,measured=[],wireframe=false,surfaceEdges=true,locale="en",pickGeneration=0,prepares=0,repaints=0,measurements=0;
const raf=new Map(),continuations=new Map(),swaps=[],view={work:10},owner={entities:new Map(),typePreview:undefined},camera={yaw:0,pitch:0,zoom:1,panX:0,panY:0};let model=owner;
const viewDirection={value:""},entity={value:""},frameControls={hidden:true},frameProgress={value:0},frameStop={},sectionStatus={},labels={en:{sectionError:"error"}},surfaceEdgesToggle={disabled:false};
const context={clearRect(){},drawImage(buffer){swaps.push(buffer.edge)}};const canvas={width:100,height:100,getBoundingClientRect:()=>({width:100,height:100}),getContext:()=>context};
const document={hidden:false,createElement:()=>({width:0,height:0,clearRect(){},getContext(){return this}})},devicePixelRatio=1,performance={now:()=>now+=4},requestAnimationFrame=fn=>{const n=++id;raf.set(n,fn);return n},cancelAnimationFrame=n=>raf.delete(n);
const hostContinuations={schedule(fn){const n=++id;continuations.set(n,fn);return()=>continuations.delete(n)}},placedPreview=()=>view,viewportDirection=()=>"front",activeSection=()=>undefined,previewProjection=()=>({project(){}}),drawMeasurement=()=>measurements++,updateControls=()=>{};
class PreviewPickIndex{}
function* drawPreview(target,settings){prepares++;target.edge=settings.surfaceEdges;yield .2;yield .6;return [{}]}
function* paintPreviewFaces(target,faces,settings){repaints++;target.edge=settings.surfaceEdges;yield .5;return faces}
`;
const api=`return {view,surfaceEdgesToggle,scheduleDraw,raf,continuations,swaps,get counts(){return {prepares,repaints,measurements,pickGeneration}},stepRaf(){const [n,f]=raf.entries().next().value||[];if(f){raf.delete(n);f()}},stepWork(){const [n,f]=continuations.entries().next().value||[];if(f){continuations.delete(n);f()}},pending:()=>pendingFrame};`;
const js=new Bun.Transpiler({loader:"ts"}).transformSync(setup+functions+api),drain=(h:any)=>{for(let i=0;i<80&&(h.raf.size||h.continuations.size);i++){h.stepRaf();h.stepWork();}};
test("paint-only toggle reuses faces and measurement without invalidating picks",()=>{const h=Function(js)();h.scheduleDraw();drain(h);expect(h.counts.prepares).toBe(1);expect(h.counts.measurements).toBe(1);h.surfaceEdgesToggle.onclick();drain(h);expect(h.counts.prepares).toBe(1);expect(h.counts.repaints).toBe(1);expect(h.counts.measurements).toBe(2);expect(h.counts.pickGeneration).toBe(0);h.surfaceEdgesToggle.disabled=true;h.surfaceEdgesToggle.onclick();expect(h.raf.size).toBe(0);});
test("toggle during a large pending frame queues a repaint using existing faces",()=>{const h=Function(js)();h.view.work=20001;h.scheduleDraw();h.stepRaf();expect(h.pending()).toBeDefined();h.surfaceEdgesToggle.onclick();drain(h);expect(h.swaps).toEqual([true,false]);expect(h.counts.prepares).toBe(1);expect(h.counts.repaints).toBe(1);expect(h.pending()).toBeUndefined();});
