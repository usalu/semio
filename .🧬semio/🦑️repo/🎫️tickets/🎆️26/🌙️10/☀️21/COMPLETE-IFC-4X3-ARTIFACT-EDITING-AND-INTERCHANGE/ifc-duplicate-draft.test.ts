import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-duplicate-draft-cases.json";
import schema from "./ifc-duplicate-draft.schema.json";
import {sourceFile,duplicateDraftSource} from "./ifc-duplicate-draft-overlay.ts";
const input=readFileSync(sourceFile,"utf8"),source=process.env.IFC_DUPLICATE_DRAFT_OVERLAY==="1"?duplicateDraftSource(input):input;
const start=source.indexOf("duplicateWallForm.onsubmit = event => {"),end=source.indexOf("\n};\n\ndeleteApply.onclick",start);
if(start<0||end<0)throw Error("Duplicate handler anchors changed");
const handler=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end+3));
async function exercise(type:string,mode="success"){
 const form:any={hidden:false},other={},dirty=new Set([form,other]),versions=new WeakMap<object,number>([[form,1]]),x={value:"2",valueAsNumber:2,validity:{badInput:false}},y={value:"0",valueAsNumber:0,validity:{badInput:false}};
 const selected={typeName:type,id:10n},entity={value:"10"},controller=new AbortController();let release!:()=>void;const gate=new Promise<void>(r=>release=r);let reconcile=0,published=0,running:Promise<void>|undefined;
 const history:any={revision:0,readSnapshot:async()=>({}),executeAsync:async(_a:any,_b:any,_c:any,inspect:any)=>{await gate;controller.signal.throwIfAborted();if(mode==="fail")throw Error("invalid");await inspect({},{});return mode==="noEdit"?undefined:{diff:{}};}};
 const current:any={source:{edition:"IFC4X3_ADD2",history,snapshot:{}},entities:new Map([["10",selected]])};
 const diff={entities:{added:[{entity:{name:type,id:11n}}]}};
 const env:any={duplicateWallForm:form,duplicateX:x,duplicateY:y,duplicateWall:{hidden:false},formDraftVersions:versions,dirtySelectionForms:dirty,model:current,entity,editControl:(v:any)=>v,newIfcGlobalId:()=>"guid",IfcEditHistory:{create:async()=>history},duplicateIfc4x3WallDiff:async()=>diff,duplicateIfc4x3BeamDiff:async()=>diff,duplicateIfc4x3ColumnDiff:async()=>diff,duplicateIfc4x3SlabDiff:async()=>diff,stageEdit:()=>({inspect:async()=>{},publish:()=>published++}),showEdit:()=>{},reconcileUnloadProtection:()=>reconcile++,operate:(_k:string,fn:any)=>{running=fn({signal:controller.signal});return running;}};
 const names=Object.keys(env),built=new Function(...names,`let diagnosticDraftEpoch=0;${handler};return {epoch:()=>diagnosticDraftEpoch};`)(...names.map(n=>env[n]));
 form.onsubmit({preventDefault(){}});
 if(mode==="lateEdit"){versions.set(form,2);x.value="3";}if(mode==="changedValue")x.value="3";if(mode==="abort")controller.abort();release();
 let failed=false;try{await running;}catch{failed=true;}
 return {dirty:dirty.has(form),other:dirty.has(other),reconcile,published,epoch:built.epoch(),failed};
}
test("portable case schema",()=>{const validate=new Ajv({strict:true}).compile(schema);expect(validate(cases)).toBe(true);expect(validate({...cases,extra:true})).toBe(false);});
for(const type of cases.types)test(`${type} committed draft consumed`,async()=>{const out=await exercise(type);expect(out.dirty).toBe(false);expect(out.other).toBe(true);expect(out.reconcile).toBe(1);expect(out.epoch).toBe(1);expect(out.published).toBe(1);});
for(const mode of cases.failureModes)test(`${mode} retains draft`,async()=>{const out=await exercise("IFCWALL",mode);expect(out.dirty).toBe(true);expect(out.other).toBe(true);expect(out.reconcile).toBe(0);expect(out.epoch).toBe(0);if(mode==="abort"||mode==="fail")expect(out.failed).toBe(true);});
