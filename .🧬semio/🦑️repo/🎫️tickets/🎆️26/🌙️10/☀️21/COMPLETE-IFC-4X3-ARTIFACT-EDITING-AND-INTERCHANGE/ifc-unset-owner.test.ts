import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {text as fixture} from "./ifc-logical-fixture.ts";
if(process.env.IFC_UNSET_SOURCE_OVERLAY==="1")(await import("./ifc-unset-owner-overlay.ts")).register();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(root+"/🚪️io/step.ts"),{inspectScalarProperties,editPropertyScalar}=await import(root+"/🧪️prototype/properties.ts");
const input=fixture.replace("IFCLOGICAL(.U.)","$");
test("private unset remains a visible untyped row under the existing owner census",async()=>{const rows=await inspectScalarProperties(await parseIfc4x3Step(input),16n,{});expect(rows).toHaveLength(1);expect(rows[0]).toMatchObject({id:17n,index:2,setId:18n,kind:"unset",type:"",shared:false,unit:undefined});expect(()=>editPropertyScalar(rows[0],"","en")).toThrow()});
test("shared property and shared set are not private",async()=>{for(const text of [input.replace("(#17));","(#17,#17));"),input.replace("(#16),#18);","(#16,#1),#18);")]){const rows=await inspectScalarProperties(await parseIfc4x3Step(text),16n,{});expect(rows).toHaveLength(1);expect(rows[0].shared).toBe(true)}});
test("explicit unit remains visible and distinguishable from no unit",async()=>{const rows=await inspectScalarProperties(await parseIfc4x3Step(input.replace("'Decision',$,$,$);","'Decision',$,$,#1);")),16n,{});expect(rows).toHaveLength(1);expect(rows[0].unit).toBe(1n)});

test("inherited type-owned unset property remains shared",async()=>{const text=input.replace("#19=IFCRELDEFINESBYPROPERTIES('0DDDDDDDDDDDDDDDDDDDDD',$,$,$,(#16),#18);","#20=IFCWALLTYPE('0EEEEEEEEEEEEEEEEEEEEE',$,$,$,$,(#18),$,$,$,.NOTDEFINED.);\n#21=IFCRELDEFINESBYTYPE('0FFFFFFFFFFFFFFFFFFFFF',$,$,$,(#16),#20);");const snapshot=await parseIfc4x3Step(text);for(const product of [16n,20n]){const rows=await inspectScalarProperties(snapshot,product,{});expect(rows).toHaveLength(1);expect(rows[0]).toMatchObject({id:17n,kind:"unset",shared:true,typeOwner:20n})}});
