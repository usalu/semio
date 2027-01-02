import {expect,test} from "bun:test";
import {Matrix4,Vector3} from "three";
import {readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {parsePatch,applyPatch} from "diff";
import Parser from "web-tree-sitter";
const t=import.meta.dirname,g=join(t,"🗑️generated"),stage=join(g,"bim-ifc-storey-placement-patch"),sha=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
const near=(a:number,b:number)=>Math.abs(a-b)<1e-8;
test("independent frame and stacking vectors",()=>{
 const building=new Matrix4().makeTranslation(10,20,5).multiply(new Matrix4().makeRotationZ(Math.PI/2));
 const local=new Matrix4().makeTranslation(0,0,3.2).multiply(new Matrix4().makeRotationZ(Math.PI/4)),world=building.clone().multiply(local);
 const recovered=building.clone().invert().multiply(world),origin=new Vector3().setFromMatrixPosition(recovered);
 expect(near(origin.x,0)&&near(origin.y,0)&&near(origin.z,3.2)).toBe(true);
 const product=new Vector3(.2,.2,5.6),roundTrip=product.clone().applyMatrix4(building).applyMatrix4(building.clone().invert());expect(roundTrip.distanceTo(product)<1e-8).toBe(true);
 const upright=(m:Matrix4)=>{const axis=new Vector3(0,0,1).transformDirection(m);return near(axis.x,0)&&near(axis.y,0)&&near(axis.z,1);};
 expect(upright(local)).toBe(true);expect(upright(new Matrix4().makeRotationX(.2))).toBe(false);
 const resolve=(e:number[])=>{const heights=e.map((value,i)=>i+1<e.length?e[i+1]-value:3);let z=0;return heights.map(h=>{const here=z;z+=h;return here;});};
 expect(resolve([0,3.2])).toEqual([0,3.2]);expect(resolve([1.5,4.7])[0]).not.toBe(1.5);
 const choose=(explicit:number|null,placement:number|null,valid:boolean)=>explicit!==null?explicit:valid?placement:null;expect(choose(2,9,false)).toBe(2);expect(choose(null,3.2,true)).toBe(3.2);expect(choose(null,3.2,false)).toBeNull();expect(choose(null,null,true)).toBeNull();
 const negativeBase=0-3;expect(negativeBase).toBe(-3);expect(resolve([0,3.2])).toEqual([0,3.2]);
});
test("staged source uses checked frames and native stacking authority",async()=>{
 const descriptor=await readFile(join(stage,"patch-stage.json"));expect(sha(descriptor)).toBe("ce6234aa25810ec23dece6979ea2676e470b2328baad75147e80737e58285ada");const d=JSON.parse(descriptor.toString());expect(d.baseReviewSha256).toBe("9b1f5bbd5b0c32e7c70e5a073ecca0784f178f1278fbbf1cc3ca2c632ea4af69");
 const patch=await readFile(join(stage,"input.patch"));expect(sha(patch)).toBe(d.patchSha256);const sections=parsePatch(patch.toString());expect(sections.length).toBe(2);
 const inputs=await Promise.all(d.files.map((x:any)=>readFile(join(g,"sheet-objects",x.pre))));await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules","tree-sitter-wasms","out","tree-sitter-rust.wasm")));
 const out=inputs.map((input,n)=>{expect(sha(input)).toBe(d.files[n].pre);const text=applyPatch(input.toString(),sections[n]);expect(typeof text).toBe("string");expect(sha(text as string)).toBe(d.files[n].post);const tree=parser.parse(text as string);expect(tree&&!tree.rootNode.hasError()).toBe(true);return text as string;});
 for(const token of ["checked_world(", "invalid_building_world", "relative_to(", "stackings(&draft)", "resolve(&draft", "unrepresentable-storey-placement", "invalid-ifc-placement", "invalid-storey-elevation", "field.as_real().filter", "rows.retain(|row| !row.from_placement)"])expect(out[0]).toContain(token);
 expect(out[1]).toContain("IFCBUILDINGSTOREY");expect(out[1]).toContain("unrepresentable-storey-placement");expect(out[1]).toContain("invalid-storey-elevation");
 for(const [name,pin] of [["ifc-storey-placement-no-elevation.ifc","5f876d53705c4abb710612867a59e321c02a4b49c115b6a4287097599d25be6b"],["ifc-storey-placement-rotated.ifc","798538c5dfcf992e12b80fa0d645ecdf39eb3dd7436328da3c462aa6adec6a84"],["ifc-storey-placement-rotated-mm.ifc","568a75fe7ed5ac79ea89e7296d6a611bf0a5d7364f28a12951c1a2bff2b7cd95"]])expect(sha(await readFile(join(t,name)))).toBe(pin);
});

test("frozen Storey fields and native resolver exports match the staged use",async()=>{
 const receipt=JSON.parse(await readFile(join(g,"bim-candidate-source-1625.json"),"utf8"));
 const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/",construction=await readFile(join(receipt.root,base+"🧬️schema/📸️snapshot/🧱️entities/🏗️construction/🦀️.rs"),"utf8"),levels=await readFile(join(receipt.root,base+"🧬️schema/💡️inferences/🏢️storey-levels/🦀️.rs"),"utf8");
 await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules","tree-sitter-wasms","out","tree-sitter-rust.wasm")));
 const item=parser.parse(construction)!.rootNode.descendantsOfType("struct_item").find(n=>n.childForFieldName("name")?.text==="Storey");expect(item).toBeDefined();
 const declared=item!.childForFieldName("body")!.namedChildren.filter(n=>n.type==="field_declaration").map(n=>n.childForFieldName("name")!.text).sort();
 const d=JSON.parse(await readFile(join(stage,"patch-stage.json"),"utf8")),patch=parsePatch((await readFile(join(stage,"input.patch"))).toString()),pre=await readFile(join(g,"sheet-objects",d.files[0].pre),"utf8"),source=applyPatch(pre,patch[0]);expect(typeof source).toBe("string");
 const expr=parser.parse(source as string)!.rootNode.descendantsOfType("struct_expression").find(n=>n.text.startsWith("Storey { building: building.to_string()"));expect(expr).toBeDefined();
 const fields=expr!.childForFieldName("body")!.namedChildren.map(n=>n.childForFieldName("name")?.text??n.namedChildren[0]?.text).sort();expect(fields).toEqual(declared);
 expect(levels).toContain("pub fn stackings(");expect(levels).toContain("pub fn resolve(");
});

test("language-neutral authority and rejection vectors",async()=>{
 const Ajv=(await import("ajv")).default,schema=JSON.parse(await readFile(join(t,"bim-ifc-storey-placement.schema.json"),"utf8")),vectors=JSON.parse(await readFile(join(t,"bim-ifc-storey-placement.vectors.json"),"utf8"));
 const valid=new Ajv({allowUnionTypes:true}).compile(schema);expect(valid(vectors)).toBe(true);
 for(const row of vectors.cases){
  const hasExplicit=row.explicit!==null,value=hasExplicit?(typeof row.explicit==="number"&&Number.isFinite(row.explicit)?row.explicit:null):(row.placementValid?row.placement:null);
  const reason=value!==null?null:hasExplicit?"invalid-storey-elevation":"invalid-ifc-placement";
  expect(value).toBe(row.expected);expect(reason).toBe(row.reason);
 }
});
