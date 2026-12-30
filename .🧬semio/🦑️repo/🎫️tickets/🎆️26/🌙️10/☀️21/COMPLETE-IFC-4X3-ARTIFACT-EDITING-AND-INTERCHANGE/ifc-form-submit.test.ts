import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-form-submit-cases.json";
import schema from "./ifc-form-submit.schema.json";
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts"),base=await Bun.file(app).text();
const active=process.env.IFC_FORM_SUBMIT_OVERLAY==="1",source=active?(await import("./ifc-form-submit-overlay.ts")).formSubmitSource(base):base;
function section(start:string,end:string){const a=source.indexOf(start),b=source.indexOf(end,a);if(a<0||b<0)throw Error("missing "+start);return source.slice(a,b);}
const helper=source.includes("function captureSubmittedForm(")?section("function captureSubmittedForm(","type DiagnosticDraftSnapshot"):"";
const handlers=section("propertyCreateForm.onsubmit =","inspectGeometry.onclick")+section("openingForm.onsubmit =","fillingDepthTitle.onclick");
const setup=`
class HTMLInputElement {constructor(value=""){this.value=value;this.checked=false;this.validity={badInput:false};this.valueAsNumber=Number(value)}}
class HTMLTextAreaElement {constructor(value=""){this.value=value}}
class HTMLSelectElement {constructor(value=""){this.value=value}}
let task,model,openingRevision=0,openingRead,openingMode="create",openingOwner="16",locale="en",diagnosticDraftEpoch=0,reconciled=0,published=0,mode="success";
const propertyCreateType=new HTMLSelectElement("IFCLABEL"),propertyCreateBoolean=new HTMLSelectElement("T"),propertyCreateValue=new HTMLInputElement("value"),propertyCreateSet=new HTMLInputElement("set"),propertyCreateName=new HTMLInputElement("name");
const openingX=new HTMLInputElement("0"),openingY=new HTMLInputElement("0"),openingZ=new HTMLInputElement("0"),openingLength=new HTMLInputElement("1"),openingThickness=new HTMLInputElement(".2"),openingHeight=new HTMLInputElement("1");
const propertyCreateForm={elements:[propertyCreateType,propertyCreateBoolean,propertyCreateValue,propertyCreateSet,propertyCreateName]},openingForm={elements:[openingX,openingY,openingZ,openingLength,openingThickness,openingHeight]},otherForm={},dirtySelectionForms=new Set([propertyCreateForm,openingForm,otherForm]),formDraftVersions=new WeakMap([[propertyCreateForm,1],[openingForm,1]]),entity={value:"16"};
const propertyCreate={hidden:false},openingFields={disabled:false},controller=new AbortController();let release;const gate=new Promise(r=>release=r);
const labels={en:{}},history={revision:0,readSnapshot:async()=>({}),executeAsync:async(_a,_b,_c,inspect)=>{await gate;controller.signal.throwIfAborted();if(mode==="fail")throw Error("invalid");await inspect({},{});return mode==="noEdit"?undefined:{diff:{entities:{added:[{entity:{id:2n}}]}}}}},sourceModel={edition:"IFC4X3_ADD2",snapshot:{},history},current={source:sourceModel,entities:new Map([["16",{id:16n}]]),openingWork:0};model=current;
const editControl=()=>({}),newIfcGlobalId=()=>"guid",authoredPropertyValue=()=>({}),createIfc4x3PropertyDiffSteps=()=>({}),insertIfc4x3WallOpeningSteps=()=>({}),editIfc4x3WallOpeningSteps=()=>({}),moveIfc4x3FilledWallOpeningSteps=()=>({});
const runIfcIoSteps=async()=>({entities:{added:[{entity:{name:"IFCPROPERTYSINGLEVALUE",id:2n}}]}}),IfcEditHistory={create:async()=>history},stageEdit=()=>({publish(){published++},async inspect(){}}),showEdit=()=>{},reconcileUnloadProtection=()=>reconciled++;
const operate=(_kind,fn)=>{task=fn({signal:controller.signal})};
`;
const api=`return {propertyCreateForm,openingForm,otherForm,dirtySelectionForms,propertyCreateName,openingX,formDraftVersions,submit(form){form.onsubmit({preventDefault(){}})},release,abort:()=>controller.abort(),setMode:value=>mode=value,wait:()=>task,published:()=>published,reconciled:()=>reconciled,epoch:()=>diagnosticDraftEpoch};`;
const js=new Bun.Transpiler({loader:"ts"}).transformSync(setup+helper+handlers+api);
for(const row of cases.forms){
 test(row+" successful commit clears submitted dirty form only",async()=>{const h=Function(js)();h.submit(h[row]);h.release();await h.wait();expect(h.dirtySelectionForms.has(h[row])).toBe(false);expect(h.dirtySelectionForms.has(h.otherForm)).toBe(true);expect(h.published()).toBe(1);expect(h.reconciled()).toBe(1);});
 test(row+" later edit aborts before publication",async()=>{const h=Function(js)(),control=row==="propertyCreateForm"?h.propertyCreateName:h.openingX;h.submit(h[row]);control.value="later";h.formDraftVersions.set(h[row],2);h.release();await expect(h.wait()).rejects.toThrow();expect(control.value).toBe("later");expect(h.dirtySelectionForms.has(h[row])).toBe(true);expect(h.published()).toBe(0);});
 test(row+" silently changed value aborts before publication",async()=>{const h=Function(js)(),control=row==="propertyCreateForm"?h.propertyCreateName:h.openingX;h.submit(h[row]);control.value="later";h.release();await expect(h.wait()).rejects.toThrow();expect(control.value).toBe("later");expect(h.dirtySelectionForms.has(h[row])).toBe(true);expect(h.published()).toBe(0);});
 test(row+" cancellation retains draft",async()=>{const h=Function(js)();h.submit(h[row]);h.abort();h.release();await expect(h.wait()).rejects.toThrow();expect(h.dirtySelectionForms.has(h[row])).toBe(true);expect(h.published()).toBe(0);});
 test(row+" invalid or no-op commit retains draft",async()=>{for(const mode of ["fail","noEdit"]){const h=Function(js)();h.setMode(mode);h.submit(h[row]);h.release();if(mode==="fail")await expect(h.wait()).rejects.toThrow();else await h.wait();expect(h.dirtySelectionForms.has(h[row])).toBe(true);expect(h.reconciled()).toBe(0);}});
}
test("neutral schema",()=>{const v=new Ajv({strict:true}).compile(schema);expect(v(cases)).toBe(true);expect(v({...cases,unexpected:1})).toBe(false);});
