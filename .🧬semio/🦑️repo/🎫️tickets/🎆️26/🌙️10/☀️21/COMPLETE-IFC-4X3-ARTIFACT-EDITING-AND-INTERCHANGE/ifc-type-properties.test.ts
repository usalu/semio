import {expect,test} from "bun:test";
import Ajv from "ajv/dist/2020";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import cases from "./ifc-type-properties-cases.json";
import schema from "./ifc-type-properties.schema.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
if(process.env.IFC_TYPE_PROPERTIES_OVERLAY==="1")(await import("./ifc-type-properties-overlay.ts")).register();
const {parseIfc4x3Step}=await import(root+"/🚪️io/step.ts");
const {inspectScalarProperties}=await import(root+"/🧪️prototype/properties.ts");
const bytes=await Bun.file(root+"/🧪️fixtures/"+cases.fixture).arrayBuffer();
const input=new TextDecoder().decode(bytes);
const snapshot=await parseIfc4x3Step(input);
test("neutral schema",()=>{const v=new Ajv({strict:true}).compile(schema);expect(v(cases)).toBe(true);expect(v({...cases,unexpected:true})).toBe(false);});
test("independent WebIFC confirms official type and scalar values",async()=>{
 const web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),api=new web.IfcAPI();await api.Init();const model=api.OpenModel(new Uint8Array(bytes));
 try{const rel=api.GetLine(model,82),type=api.GetLine(model,81),set=api.GetLine(model,85);expect(rel.RelatingType.value).toBe(cases.typeOwner);expect(rel.RelatedObjects.map((x:any)=>x.value)).toContain(89);expect(rel.RelatedObjects.map((x:any)=>x.value)).toContain(105);expect(type.HasPropertySets.map((x:any)=>x.value)).toContain(cases.setId);for(const row of cases.cases[0]!.rows){expect(set.HasProperties.map((x:any)=>x.value)).toContain(row.id);const property=api.GetLine(model,row.id);expect(property.Name.value).toBe(row.name);expect(property.NominalValue.name).toBe(row.type);expect(property.NominalValue.value).toBe(Number(row.value));}}finally{api.CloseModel(model);}
});
for(const row of cases.cases)test(row.id,async()=>{const actual=await inspectScalarProperties(snapshot,BigInt(row.product),{});for(const item of row.rows){const property=actual.find((x:any)=>x.id===BigInt(item.id)&&x.typeOwner===BigInt(cases.typeOwner));expect(property).toBeDefined();expect(property).toMatchObject({name:item.name,type:item.type,value:item.value,setId:BigInt(cases.setId),setName:"SizeSet",typeOwner:BigInt(cases.typeOwner),shared:true});}});
test("occurrence and type properties with equal names remain distinct",async()=>{const position=input.lastIndexOf("ENDSEC;");expect(position).toBeGreaterThan(0);const added="#900001=IFCPROPERTYSINGLEVALUE('Height',$,IFCLENGTHMEASURE(42.),$);\n#900002=IFCPROPERTYSET('0KEb1WVHHEhQZ4xbbd6b2c',#1,'SizeSet',$,(#900001));\n#900003=IFCRELDEFINESBYPROPERTIES('1DDWFfD5f3YQgIl2Q_QABN',#1,$,$,(#89),#900002);\n";const changed=input.slice(0,position)+added+input.slice(position);const actual=await inspectScalarProperties(await parseIfc4x3Step(changed),89n,{});const rows=actual.filter((x:any)=>x.name==="Height"&&x.setName==="SizeSet");expect(rows).toHaveLength(2);expect(rows[0].id).toBe(900001n);expect(rows.find((x:any)=>x.id===83n)).toMatchObject({value:"167",typeOwner:81n,shared:true});expect(rows.find((x:any)=>x.id===900001n)).toMatchObject({value:"42",shared:false});expect(rows.find((x:any)=>x.id===900001n).typeOwner).toBeUndefined();});
test("untyped occurrence has no type-derived rows",async()=>{const changed=input.replace("(#89,#105,","(#105,");expect(changed).not.toBe(input);const actual=await inspectScalarProperties(await parseIfc4x3Step(changed),89n,{});expect(actual.filter((x:any)=>x.typeOwner!==undefined)).toEqual([]);});
test("malformed type relationship is ignored",async()=>{const line=input.split("\n").find(x=>x.startsWith("#82="))!;const changed=input.replace(line,line.replace(",#81);",",$);"));expect(changed).not.toBe(input);const actual=await inspectScalarProperties(await parseIfc4x3Step(changed),89n,{});expect(actual.filter((x:any)=>x.typeOwner!==undefined)).toEqual([]);});

test("one physical property referenced from occurrence and type is shown once with direct precedence",async()=>{const position=input.lastIndexOf("ENDSEC;");const added="#900002=IFCPROPERTYSET('0KEb1WVHHEhQZ4xbbd6b2c',#1,'DirectSet',$,(#83));\n#900003=IFCRELDEFINESBYPROPERTIES('1DDWFfD5f3YQgIl2Q_QABN',#1,$,$,(#89),#900002);\n";const actual=await inspectScalarProperties(await parseIfc4x3Step(input.slice(0,position)+added+input.slice(position)),89n,{});const rows=actual.filter((x:any)=>x.id===83n);expect(rows).toHaveLength(1);expect(rows[0]).toMatchObject({setName:"DirectSet",shared:true});expect(rows[0].typeOwner).toBeUndefined();});
test("ambiguous multiple type relationships are refused",async()=>{const position=input.lastIndexOf("ENDSEC;");const added="#900004=IFCRELDEFINESBYTYPE('1DDWFfD5f3YQgIl2Q_QABN',#1,$,$,(#89),#81);\n";const actual=await inspectScalarProperties(await parseIfc4x3Step(input.slice(0,position)+added+input.slice(position)),89n,{});expect(actual.filter((x:any)=>x.typeOwner!==undefined)).toEqual([]);});
