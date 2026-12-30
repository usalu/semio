import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {Vector3} from "three";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-type-measure-cases.json";
import schema from "./ifc-type-measure.schema.json";
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts"),base=await Bun.file(app).text();
const source=process.env.IFC_TYPE_MEASURE_OVERLAY==="1"?(await import("./ifc-type-measure-overlay.ts")).typeMeasureSource(base):base;
function section(start:string,end:string){const a=source.indexOf(start),b=source.indexOf(end,a);if(a<0||b<0)throw Error("missing seam "+start);return source.slice(a,b);}
const functions=section("function measurementDistance(","function updateControls()")+section("function closeTypePreview(","typePreviewButton.onclick")+section("function scheduleSectionDraw(): void {","wireframeToggle.onclick")+section("function* lastPaintedFirst(","const viewport =");
const markerLine=source.split("\n").find(x=>x.includes("drawMeasurement(context"))!;const markerPredicate=markerLine.slice(markerLine.indexOf("if (")+4,markerLine.indexOf(") drawMeasurement"));
const setup=`
let pickGeneration=0,measuring=true,measured=[],locale="en",operation,selected="",redraws=0,validFrame=true,slow=false,clock=0,pendingPick;
const placed={meshes:[{}]},type={meshes:[{}]},camera={},model={source:{edition:"IFC4X3_ADD2"},typePreview:{id:"t",view:type,placedCamera:{},placedSection:{enabled:false,axis:"x",side:"positive",offset:"0"}}};
const input={},paint={opacity:1},face={points:[[0,0,0],[10,0,0],[0,10,0]],paint,target:"t"};
let rendered={view:type,width:10,height:10,input,faces:[face],projection:{unproject:(x,y,z)=>[x,y,z]}};
const canvas={width:10,height:10,clientWidth:10,clientHeight:10,clientLeft:0,clientTop:0,dataset:{},getBoundingClientRect:()=>({left:0,top:0})};
const measure={disabled:false,setAttribute(){},removeAttribute(){}},measureNotice={textContent:"",hidden:true,id:"notice"},measureControls={},measureCenter={},measureClear={},measureStatus={textContent:""};
const labels={en:{measureFirst:"first",measureSecond:"second",measureMiss:"miss",measureUnverified:"units",measureRange:"range"}};
const sectionEnabled={},sectionAxis={},sectionSide={},sectionOffset={},entity={disabled:false},performance={now:()=>slow?(clock+=10):0},hostContinuations={schedule(fn){pendingPick=fn}};
const placedPreview=()=>placed,frameInput=()=>input,sameFrameInput=()=>validFrame,scheduleDraw=()=>redraws++,requestOrdinarySelection=target=>selected=target;
const setSectionRange=()=>{},updateSectionStatus=()=>{},invalidatePreviewFrame=()=>{},updateControls=()=>{};
`;
const api=`
return {model,type,placed,measureStatus,measure,face,measurementAvailable,updateMeasurement,pickFace,closeTypePreview,resetMeasurement,scheduleSectionDraw,setSlow(v){slow=v},resumePick(){pendingPick?.()},get hasPendingPick(){return !!pendingPick},setMeasuring(v){measuring=v},setValid(v){validFrame=v},setRenderedView(v){rendered.view=v},get measured(){return measured},get selected(){return selected}};
`;
const js=new Bun.Transpiler({loader:"ts"}).transformSync(setup+functions+api);
const marker=new Function("measuring","view","model","placedPreview","return "+markerPredicate);
test("type surface measurement uses SI, not entity selection",()=>{const h=Function(js)();expect(h.measurementAvailable()).toBe(true);h.updateMeasurement();expect(h.measure.disabled).toBe(false);h.pickFace(...cases.first);h.pickFace(...cases.second);const expected=new Vector3(...cases.first,0).distanceTo(new Vector3(...cases.second,0));expect(expected).toBe(cases.metres);expect(h.measured).toHaveLength(2);expect(h.measureStatus.textContent).toBe(cases.metres+" m");expect(h.selected).toBe("");});
test("stale frame and ordinary type picking cannot select",()=>{const h=Function(js)();h.setValid(false);h.pickFace(...cases.first);expect(h.measured).toHaveLength(0);h.setValid(true);h.setMeasuring(false);h.pickFace(...cases.first);expect(h.selected).toBe("");});
test("return closes type measurement and clears markers",()=>{const h=Function(js)();h.pickFace(...cases.first);h.closeTypePreview(h.model);expect(h.model.typePreview).toBeUndefined();expect(h.measured).toHaveLength(0);expect(h.measureStatus.textContent).toBe("");});
test("neutral schema",()=>{const v=new Ajv({strict:true}).compile(schema);expect(v(cases)).toBe(true);expect(v({...cases,unexpected:1})).toBe(false);});

test("marker paints only on active measured view",()=>{const h=Function(js)();expect(marker(true,h.type,h.model,()=>h.placed)).toBe(true);expect(marker(true,h.placed,h.model,()=>h.placed)).toBe(false);expect(marker(false,h.type,h.model,()=>h.placed)).toBe(false);});

test("earlier placed model converts source units to metres",()=>{const h=Function(js)();h.model.typePreview=undefined;h.model.source={edition:"IFC2X3",metresPerUnit:.001};h.setRenderedView(h.placed);expect(h.measurementAvailable()).toBe(true);h.pickFace(...cases.first);h.pickFace(...cases.second);expect(h.measureStatus.textContent).toBe("0.002 m");h.model.source.metresPerUnit=undefined;expect(h.measurementAvailable()).toBe(false);});

test("section change clears markers and invalidates queued pick",()=>{const h=Function(js)();h.pickFace(...cases.first);expect(h.measured).toHaveLength(1);h.setSlow(true);h.pickFace(...cases.second);expect(h.hasPendingPick).toBe(true);h.scheduleSectionDraw();h.resumePick();expect(h.measured).toHaveLength(0);expect(h.measureStatus.textContent).toBe("first");});
