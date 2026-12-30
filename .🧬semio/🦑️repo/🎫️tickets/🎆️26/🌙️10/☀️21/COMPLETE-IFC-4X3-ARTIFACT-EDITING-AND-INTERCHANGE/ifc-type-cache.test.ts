import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-type-cache-cases.json";
import schema from "./ifc-type-cache.schema.json";
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts"),base=await Bun.file(app).text();
const source=process.env.IFC_TYPE_CACHE_OVERLAY==="1"?(await import("./ifc-type-cache-overlay.ts")).typeCacheSource(base):base;
const start=source.indexOf("function openSectionForType("),end=source.indexOf("function diagnosticMetadataDiff",start);if(start<0||end<0)throw Error("type cache seam");const handlers=source.slice(start,end);
const setup=`
let task,model,editIdentity={},previewCalls=0,frameCalls=0,work=10,fail=false,empty=false,aborted=false,activationFail=false,findings=[],gate,release,draws=0,measurementResets=0;
const typePreviewButton={},entity={value:"1"},slot1={id:1n,typeProduct:true},slot2={id:2n,typeProduct:true},sourceModel={edition:"IFC4X3_ADD2",snapshot:{}},current={source:sourceModel,entities:new Map([["1",slot1],["2",slot2]]),hasTextureMaps:false};model=current;
const camera={yaw:.4,pitch:.2,zoom:2,panX:.1,panY:.2},initialCamera={yaw:0,pitch:0,zoom:1,panX:0,panY:0};
const sectionEnabled={checked:true},sectionAxis={value:"x"},sectionSide={value:"positive"},sectionOffset={value:"3"},canvas={getBoundingClientRect:()=>({width:100,height:100})};
const resetSection=()=>{sectionEnabled.checked=false},resetMeasurement=()=>measurementResets++,setSectionRange=()=>{},updateSectionStatus=()=>{},invalidatePreviewFrame=()=>{},updateControls=()=>{},modelStatus=()=>{},scheduleDraw=()=>draws++;
const focusPreviewBounds=(_view,c)=>{if(activationFail)throw Error("activation");return {...c,zoom:.8}},editControl=x=>x;
const previewIfc4x3Type=async()=>{previewCalls++;if(gate)await gate;if(fail)throw Error("failure");return {artifact:empty?[]:[{}],diagnostics:findings}};
const frameModel=async()=>{frameCalls++;return {work,bounds:{min:[0,0,0],max:[1,1,1]},center:[0,0,0],radius:1}};
const prepareTextures=async()=>({textures:new Map(),findings:[]});
const operate=(_kind,fn)=>{const signal={throwIfAborted(){if(aborted)throw Error("aborted")}};task=fn({signal});return task};
`;
const api=`
return {current,entity,camera,sectionEnabled,sectionOffset,button:typePreviewButton,wait:()=>task,get calls(){return [previewCalls,frameCalls]},get resets(){return measurementResets},setWork(v){work=v},setFail(v){fail=v},setEmpty(v){empty=v},setAborted(v){aborted=v},setActivationFail(v){activationFail=v},setFindings(v){findings=v},setTexture(v){current.hasTextureMaps=v},edit(){editIdentity={}},replaceSource(){current.source={...current.source}},replaceSlot(){current.entities.set("1",{...slot1})},replace(){model={...current,typePreview:undefined}},hold(){gate=new Promise(r=>release=r)},release(){release()},get selectedModel(){return model}};
`;
const js=new Bun.Transpiler({loader:"ts"}).transformSync(setup+handlers+api);
for(const row of cases.reuse)test(row.id,async()=>{const h=Function(js)();h.setWork(row.work);h.setTexture(row.textured);h.button.onclick();await h.wait();expect(h.current.typePreview).toBeDefined();h.button.onclick();h.button.onclick();await h.wait();expect(h.calls).toEqual([row.expectedCalls,row.expectedCalls]);});
test("edit and type identity invalidate reuse",async()=>{const h=Function(js)();h.button.onclick();await h.wait();h.button.onclick();h.edit();h.button.onclick();await h.wait();h.button.onclick();h.entity.value="2";h.button.onclick();await h.wait();expect(h.calls).toEqual([3,3]);});
test("reopen captures current placed camera and section and resets measurement",async()=>{const h=Function(js)();h.button.onclick();await h.wait();h.button.onclick();h.camera.yaw=1.2;h.sectionEnabled.checked=true;h.sectionOffset.value="9";h.button.onclick();await h.wait();h.button.onclick();expect(h.camera.yaw).toBe(1.2);expect(h.sectionEnabled.checked).toBe(true);expect(h.sectionOffset.value).toBe("9");expect(h.resets).toBe(4);});
test("failure is not cached",async()=>{const h=Function(js)();h.setFail(true);h.button.onclick();await expect(h.wait()).rejects.toThrow();h.setFail(false);h.button.onclick();await h.wait();expect(h.calls[0]).toBe(2);});
test("cancelled load is not cached",async()=>{const h=Function(js)();h.setAborted(true);h.button.onclick();await expect(h.wait()).rejects.toThrow();expect(h.current.typePreview).toBeUndefined();h.setAborted(false);h.button.onclick();await h.wait();expect(h.calls[0]).toBe(1);});
test("model replacement while awaiting cannot publish stale view",async()=>{const h=Function(js)();h.hold();h.button.onclick();h.replace();h.release();await h.wait().catch(()=>{});expect(h.selectedModel.typePreview).toBeUndefined();expect(h.current.typePreview).toBeUndefined();});
test("neutral schema",()=>{const v=new Ajv({strict:true}).compile(schema);expect(v(cases)).toBe(true);expect(v({...cases,unexpected:true})).toBe(false);});

test("edit during await cannot publish or seed cache",async()=>{const h=Function(js)();h.hold();h.button.onclick();h.edit();h.release();await h.wait().catch(()=>{});expect(h.current.typePreview).toBeUndefined();h.button.onclick();await h.wait();expect(h.calls[0]).toBe(2);});
test("selection change during await cannot publish or seed cache",async()=>{const h=Function(js)();h.hold();h.button.onclick();h.entity.value="2";h.release();await h.wait().catch(()=>{});expect(h.current.typePreview).toBeUndefined();h.button.onclick();await h.wait();expect(h.calls[0]).toBe(2);});

test("empty unsupported result is not cached",async()=>{const h=Function(js)();h.setEmpty(true);h.button.onclick();await h.wait();if(h.current.typePreview)h.button.onclick();h.button.onclick();await h.wait();expect(h.calls[0]).toBe(2);});

test("error findings are never cached",async()=>{const h=Function(js)();h.setFindings([{severity:"error"}]);h.button.onclick();await h.wait();h.button.onclick();h.button.onclick();await h.wait();expect(h.calls[0]).toBe(2);});
for(const change of ["replaceSource","replaceSlot"])test(change+" during await refuses stale publication",async()=>{const h=Function(js)();h.hold();h.button.onclick();h[change]();h.release();await h.wait().catch(()=>{});expect(h.current.typePreview).toBeUndefined();h.button.onclick();await h.wait();expect(h.calls[0]).toBe(2);});
test("texture owner change during await refuses stale publication",async()=>{const h=Function(js)();h.hold();h.button.onclick();h.setTexture(true);h.release();await h.wait().catch(()=>{});expect(h.current.typePreview).toBeUndefined();h.button.onclick();await h.wait();expect(h.calls[0]).toBe(2);});
test("activation failure is never cached",async()=>{const h=Function(js)();h.setActivationFail(true);h.button.onclick();await expect(h.wait()).rejects.toThrow();expect(h.current.typePreview).toBeUndefined();h.setActivationFail(false);h.button.onclick();await h.wait();expect(h.calls[0]).toBe(2);});
test("disabled type control cannot activate a cached preview",async()=>{const h=Function(js)();h.button.onclick();await h.wait();h.button.onclick();h.button.disabled=true;h.button.onclick();expect(h.current.typePreview).toBeUndefined();expect(h.calls[0]).toBe(1);});
