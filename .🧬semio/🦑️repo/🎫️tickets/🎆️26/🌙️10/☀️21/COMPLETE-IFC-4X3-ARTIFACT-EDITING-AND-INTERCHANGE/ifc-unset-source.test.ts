import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {validateScalar} from "./ifc-scalar-source-validation-fixture.ts";
import {text as fixture} from "./ifc-logical-fixture.ts";
import cases from "./ifc-unset-source-cases.json";
if(process.env.IFC_UNSET_SOURCE_OVERLAY==="1")(await import("./ifc-unset-source-overlay.ts")).register();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(root+"/🚪️io/step.ts");
const {IfcEditHistory}=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts");
const {planIfc4x3SourceHistory,inspectIfc4x3Source,spliceIfc4x3SourceBlob}=await import(root+"/🧪️prototype/source-edits.ts");
const bom=new Uint8Array([239,187,191]);
const source=fixture.replace("DATA;","DATA;\n/* Bäume 🚧 ; #17 */\n#1000=IFCCARTESIANPOINT((1.E-05,0.,0.));").replaceAll("\n","\r\n");
const render=async(h:any,input:string)=>{const plan=await planIfc4x3SourceHistory(h,{});expect(plan).toBeDefined();const edits=await inspectIfc4x3Source(input,plan,{},validateScalar);expect(edits).toBeDefined();const result=await spliceIfc4x3SourceBlob(new Blob([bom,input]),input,edits,{});expect(result).toBeDefined();return new Uint8Array(await result.arrayBuffer())};
const bytes=async(s:string)=>new Uint8Array(await new Blob([bom,s]).arrayBuffer());
for(const c of cases.cases)test(c.from+" → "+c.to+" retains exact bytes on edit, undo, redo",async()=>{const input=source.replace("IFCLOGICAL(.U.)",c.from),h=await IfcEditHistory.create(await parseIfc4x3Step(input));await h.executeAsync({mutation:"setEntityValue",id:17n,index:2,path:[],value:c.value},h.revision);expect(await render(h,input)).toEqual(await bytes(input.replace("#17=IFCPROPERTYSINGLEVALUE('Decision',$,"+c.from+",$);","#17=IFCPROPERTYSINGLEVALUE('Decision',$,"+c.to+",$);")));await h.undoAsync(h.revision);expect(await render(h,input)).toEqual(await bytes(input));await h.redoAsync(h.revision);expect(await render(h,input)).toEqual(await bytes(input.replace("#17=IFCPROPERTYSINGLEVALUE('Decision',$,"+c.from+",$);","#17=IFCPROPERTYSINGLEVALUE('Decision',$,"+c.to+",$);")));});
test("reject altered source owner, slot and preimage",async()=>{const h=await IfcEditHistory.create(await parseIfc4x3Step(source));await h.executeAsync({mutation:"setEntityValue",id:17n,index:2,path:[],value:{kind:"unset"}},h.revision);const p=await planIfc4x3SourceHistory(h,{});expect(p).toBeDefined();for(const input of [source.replace("IFCPROPERTYSINGLEVALUE","IFCPROPERTYLISTVALUE"),source.replace("IFCLOGICAL(.U.)","IFCLOGICAL(.T.)"),source.replace("IFCLOGICAL(.U.),$);","IFCLOGICAL(.U.),$,$);")])expect(await inspectIfc4x3Source(input,p,{},validateScalar)).toBeUndefined();});

test("retype through an explicit unset preserves original token and exact undo/redo",async()=>{const h=await IfcEditHistory.create(await parseIfc4x3Step(source));await h.executeAsync({mutation:"setEntityValue",id:17n,index:2,path:[],value:{kind:"unset"}},h.revision);await h.executeAsync({mutation:"setEntityValue",id:17n,index:2,path:[],value:{kind:"typedValue",value:{name:"IFCLABEL",items:[{kind:"string",value:"new"}]}}},h.revision);const target=source.replace("IFCLOGICAL(.U.)","IFCLABEL('new')");expect(await render(h,source)).toEqual(await bytes(target));await h.undoAsync(h.revision);expect(await render(h,source)).toEqual(await bytes(source.replace("IFCLOGICAL(.U.)","$")));await h.redoAsync(h.revision);expect(await render(h,source)).toEqual(await bytes(target))});

test("direct typed wrapper change is not admitted",async()=>{const h=await IfcEditHistory.create(await parseIfc4x3Step(source));await h.executeAsync({mutation:"setEntityValue",id:17n,index:2,path:[],value:{kind:"typedValue",value:{name:"IFCLABEL",items:[{kind:"string",value:"new"}]}}},h.revision);const p=await planIfc4x3SourceHistory(h,{});expect(p).toBeDefined();expect(await inspectIfc4x3Source(source,p,{},validateScalar)).toBeUndefined()});
