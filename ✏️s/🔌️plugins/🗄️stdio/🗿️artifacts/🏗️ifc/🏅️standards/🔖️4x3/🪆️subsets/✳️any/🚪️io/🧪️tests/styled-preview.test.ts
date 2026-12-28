/** 🎨 IFC direct item styles preserve source geometry and product identity. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import expected from "../../../../../../📐️geometry/🧪️tests/styled-ifc4x3.json";
import {parseIfc4x3Step} from "../step.ts";
import {extractIfc4x3Triangles} from "../geometry.ts";
const sourceText=()=>readFile(new URL("../../../../../../📐️geometry/🧪️tests/styled-ifc4x3.ifc",import.meta.url),"utf8");
test("direct styled items match the neutral WebIFC fixture",async()=>{
 const source=await parseIfc4x3Step(await sourceText()),before=structuredClone(source),result=await extractIfc4x3Triangles(source);
 expect(result.diagnostics).toEqual([]);expect(result.artifact).toHaveLength(expected.groups.length);
 for(const row of expected.groups){const mesh=result.artifact!.find(item=>item.entityId===BigInt(row.item));expect(mesh?.productId).toBe(BigInt(expected.product));expect(mesh?.indices.length).toBe(row.triangles*3);expect(mesh?.rgba).toEqual(row.rgba);}
 expect(source).toEqual(before);
});
test("ambiguous and one-sided styles stay neutral and report the loss",async()=>{
 const source=await parseIfc4x3Step(await sourceText()),duplicate=structuredClone(source.entities.find(row=>row.id===23n)!);duplicate.id=28n;source.entities.push(duplicate);
 source.entities.find(row=>row.id===26n)!.args[1]={kind:"enum",value:"POSITIVE"};
 const result=await extractIfc4x3Triangles(source);expect(result.artifact).toHaveLength(2);expect(result.artifact!.every(mesh=>mesh.rgba===undefined)).toBe(true);expect(result.diagnostics.filter(d=>d.code==="geometry.style-unsupported")).toHaveLength(2);
});
test("a styled host with relational openings stays neutral and reports the loss",async()=>{
 const text=(await sourceText()).replace("ENDSEC;\nEND-ISO-10303-21;","#28=IFCRELVOIDSELEMENT(\x270CCCCCCCCCCCCCCCCCCCCC\x27,$,$,$,#16,#16);\nENDSEC;\nEND-ISO-10303-21;");
 const result=await extractIfc4x3Triangles(await parseIfc4x3Step(text));expect(result.artifact).toHaveLength(2);expect(result.artifact!.every(mesh=>mesh.rgba===undefined)).toBe(true);expect(result.diagnostics.some(d=>d.code==="geometry.style-unsupported")).toBe(true);
});

test("unstyled geometry remains exactly identical to styled geometry",async()=>{
 const styled=await parseIfc4x3Step(await sourceText()),unstyled=structuredClone(styled);unstyled.entities=unstyled.entities.filter(row=>row.name!=="IFCSTYLEDITEM");
 const a=await extractIfc4x3Triangles(styled),b=await extractIfc4x3Triangles(unstyled);
 expect(a.artifact!.map(({rgba,...geometry})=>geometry)).toEqual(b.artifact);expect(b.diagnostics).toEqual([]);
});
test("plain rendering uses authored RGB and transparency",async()=>{
 const text=(await sourceText()).replace("#21=IFCSURFACESTYLESHADING(#20,0.25);","#21=IFCSURFACESTYLERENDERING(#20,0.25,$,$,$,$,$,$,.NOTDEFINED.);");
 const result=await extractIfc4x3Triangles(await parseIfc4x3Step(text));expect(result.artifact!.find(mesh=>mesh.entityId===13n)?.rgba).toEqual([0.75,0.25,0.125,0.75]);expect(result.diagnostics).toEqual([]);
});
test("invalid color channels and nontrivial rendering fall back with diagnostics",async()=>{
 const text=(await sourceText()).replace("#20=IFCCOLOURRGB(\x27Warm\x27,0.75,0.25,0.125);","#20=IFCCOLOURRGB(\x27Warm\x27,1.5,0.25,0.125);").replace("#25=IFCSURFACESTYLESHADING(#24,0.);","#25=IFCSURFACESTYLERENDERING(#24,0.,IFCNORMALISEDRATIOMEASURE(0.5),$,$,$,$,$,.NOTDEFINED.);");
 const result=await extractIfc4x3Triangles(await parseIfc4x3Step(text));expect(result.artifact!.every(mesh=>mesh.rgba===undefined)).toBe(true);expect(result.diagnostics.filter(d=>d.code==="geometry.style-unsupported")).toHaveLength(2);
});

test("mapped styled leaves stay neutral and report the unsupported mapping",async()=>{
 let text=await sourceText();text=text.replace("#14=IFCSHAPEREPRESENTATION(#5,\x27Body\x27,\x27SweptSolid\x27,(#13,#19));","#14=IFCSHAPEREPRESENTATION(#5,\x27Body\x27,\x27MappedRepresentation\x27,(#30));");
 text=text.replace("ENDSEC;\nEND-ISO-10303-21;","#28=IFCREPRESENTATIONMAP(#4,#29);\n#29=IFCSHAPEREPRESENTATION(#5,\x27Body\x27,\x27SweptSolid\x27,(#13,#19));\n#30=IFCMAPPEDITEM(#28,#31);\n#31=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#1,1.,$);\nENDSEC;\nEND-ISO-10303-21;");
 const result=await extractIfc4x3Triangles(await parseIfc4x3Step(text));expect(result.artifact).toHaveLength(2);expect(result.artifact!.every(mesh=>mesh.rgba===undefined)).toBe(true);expect(result.diagnostics.filter(d=>d.code==="geometry.style-unsupported")).toHaveLength(2);
});

test("styled boolean output stays neutral and reports the unsupported combination",async()=>{
 let text=await sourceText();text=text.replace("#14=IFCSHAPEREPRESENTATION(#5,\x27Body\x27,\x27SweptSolid\x27,(#13,#19));","#14=IFCSHAPEREPRESENTATION(#5,\x27Body\x27,\x27CSG\x27,(#28));").replace("#23=IFCSTYLEDITEM(#13,(#22),$);","#23=IFCSTYLEDITEM(#28,(#22),$);");
 text=text.replace("ENDSEC;\nEND-ISO-10303-21;","#28=IFCBOOLEANRESULT(.UNION.,#13,#19);\nENDSEC;\nEND-ISO-10303-21;");
 const result=await extractIfc4x3Triangles(await parseIfc4x3Step(text));expect(result.artifact).toHaveLength(1);expect(result.artifact![0]!.rgba).toBeUndefined();expect(result.diagnostics.some(d=>d.code==="geometry.style-unsupported")).toBe(true);
});
