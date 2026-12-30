import {expect,test} from "bun:test";
import {resolve} from "node:path";
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const base=await Bun.file(app).text();
const source=process.env.IFC_FRAME_OVERLAY==="1"?(await import("./ifc-frame-supersession-overlay.ts")).frameSupersessionSource(base):base;
function section(start:string,end:string){const a=source.indexOf(start),b=source.indexOf(end,a);if(a<0||b<0)throw Error("missing source seam "+start);return source.slice(a,b);}
const functions=section(source.includes("function frameInput(")?"function frameInput(":"function scheduleDraw(): void {","function sectionFocusOffset")+section("function showFrameProgress(","async function operate(");
const setup=`
let protectNextFrame=false,now=0,id=0,frame=0,pendingFrame,rendered,measuring=false,measured=[],wireframe=false,locale="en";
const raf=new Map(),continuations=new Map(),swaps=[],progress=[],view={work:20000},owner={entities:new Map(),typePreview:undefined},camera={yaw:0,pitch:0,zoom:1,panX:0,panY:0};
let model=owner;
const viewDirection={value:""},entity={value:""},frameControls={hidden:true},frameProgress={set value(v){progress.push(v)}},frameStop={},sectionStatus={},labels={en:{sectionError:"error"}};
const context={clearRect(){},drawImage(buffer){swaps.push(buffer.yaw)}};
const canvas={width:100,height:100,getBoundingClientRect:()=>({width:100,height:100}),getContext:()=>context};
const document={hidden:false,createElement:()=>({width:0,height:0,clearRect(){},getContext(){return this}})};
const devicePixelRatio=1,performance={now:()=>now+=4},requestAnimationFrame=fn=>{const n=++id;raf.set(n,fn);return n},cancelAnimationFrame=n=>raf.delete(n);
const hostContinuations={schedule(fn){const n=++id;continuations.set(n,fn);return()=>continuations.delete(n)}};
const placedPreview=()=>view,viewportDirection=()=>"front",activeSection=()=>undefined,previewProjection=()=>({project(){}}),drawMeasurement=()=>{};
class PreviewPickIndex{}
function* drawPreview(target,settings){target.yaw=settings.camera.yaw;yield .2;yield .6;return []}
function* paintPreviewFaces(){yield .5;return []}
`;
const api=`
return {camera,swaps,progress,raf,continuations,scheduleDraw,frameStop,setModel(v){model=v?owner:undefined},stepRaf(){const [n,f]=raf.entries().next().value||[];if(f){raf.delete(n);f()}},stepWork(){const [n,f]=continuations.entries().next().value||[];if(f){continuations.delete(n);f()}},pending:()=>pendingFrame};
`;
const js=new Bun.Transpiler({loader:"ts"}).transformSync(setup+functions+api);
test("latest same-view camera supersedes a pending large frame",()=>{
 const h=Function(js)();h.scheduleDraw();h.stepRaf();expect(h.continuations.size).toBe(1);const obsolete=[...h.continuations.values()][0] as ()=>void;
 h.camera.yaw=1;h.scheduleDraw();obsolete();
 for(let i=0;i<30&&(h.raf.size||h.continuations.size);i++){h.stepRaf();h.stepWork();}
 expect(h.swaps).toEqual([1]);expect(h.pending()).toBeUndefined();
});

test("Stop invalidates a delayed continuation",()=>{const h=Function(js)();h.scheduleDraw();h.stepRaf();const stale=[...h.continuations.values()][0] as ()=>void;h.frameStop.onclick();stale();for(let i=0;i<20&&(h.raf.size||h.continuations.size);i++){h.stepRaf();h.stepWork();}expect(h.swaps).toEqual([]);expect(h.pending()).toBeUndefined();});

test("continuous camera changes coalesce while protected work yields",()=>{const h=Function(js)();h.scheduleDraw();h.stepRaf();h.camera.yaw=1;h.scheduleDraw();h.stepRaf();h.stepWork();h.camera.yaw=2;h.scheduleDraw();h.stepWork();h.camera.yaw=3;h.scheduleDraw();for(let i=0;i<50&&(h.raf.size||h.continuations.size);i++){h.stepRaf();h.stepWork();}expect(h.swaps).toEqual([3]);expect(h.pending()).toBeUndefined();});

test("a no-model draw consumes pending protection",()=>{const h=Function(js)();h.scheduleDraw();h.stepRaf();h.camera.yaw=1;h.scheduleDraw();h.setModel(false);h.stepRaf();h.setModel(true);h.scheduleDraw();h.stepRaf();expect(h.pending()?.protected).toBe(false);});
