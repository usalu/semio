/** 🔎 Records the positive witness's texture and ownership scope. */
import {expect,test} from "bun:test";
import {makePositiveSolidFixture} from "./ifc-positive-solid-fixture.ts";
import {provePositiveTypeTexture} from "./ifc-positive-preview-proof.ts";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {previewIfc4x3Type} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";
import {decodeIfc4x3IndexedTextureMap} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/indexed-uv.ts";

const guard=()=>({signal:new AbortController().signal,isCurrent:()=>true});
async function witness(source:string){
 const snapshot=await parseIfc4x3Step(source),mesh=(await previewIfc4x3Type(snapshot,43n)).artifact![0]!;
 return {snapshot,owner:await provePositiveTypeTexture(source,mesh,guard())};
}
test("a shared representation map is refused",async()=>{
 const source=await makePositiveSolidFixture();
 const changed=source.replace(/^#43=.*;$/mu,line=>line+"\n#1001=IFCBOILERTYPE('1AAAAAAAAAAAAAAAAAAAAA',$,'shared',$,$,$,(#44),$,$,.NOTDEFINED.);");
 expect(changed).not.toEqual(source);
 const {owner}=await witness(changed);
 expect(owner).toBeUndefined();
});
test("invalid UV index is refused by the revised witness",async()=>{
 const source=await makePositiveSolidFixture();
 const changed=source.replace("#51=IFCINDEXEDTRIANGLETEXTUREMAP((#57),#48,#53,((1,3,2)","#51=IFCINDEXEDTRIANGLETEXTUREMAP((#57),#48,#53,((1,9,2)");
 expect(changed).not.toEqual(source);
 const {owner,snapshot}=await witness(changed);
 expect(owner).toBeUndefined();
 expect((await decodeIfc4x3IndexedTextureMap(snapshot,51n)).artifact).toBeUndefined();
});

test("malformed surface style arity is refused",async()=>{
 const source=await makePositiveSolidFixture();
 const changed=source.replace("#52=IFCSURFACESTYLE($,.POSITIVE.,(#54,#55));","#52=IFCSURFACESTYLE($,.POSITIVE.,(#54,#55),$);");
 expect(changed).not.toEqual(source);
 const {owner}=await witness(changed);
 expect(owner).toBeUndefined();
});

test("nested identity representation is refused",async()=>{
 const source=await makePositiveSolidFixture(),before="#46=IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#48));";
 const after=["#46=IFCSHAPEREPRESENTATION(#2,'Body','MappedRepresentation',(#1005));","#1001=IFCREPRESENTATIONMAP(#45,#1002);","#1002=IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#48));","#1003=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#47,1.,$);","#1005=IFCMAPPEDITEM(#1001,#1003);"].join("\n");
 const changed=source.replace(before,after);expect(changed).not.toEqual(source);
 const {owner}=await witness(changed);expect(owner).toBeUndefined();
});

test("nested reflected representation is refused",async()=>{
 const source=await makePositiveSolidFixture(),before="#46=IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#48));";
 const after=["#46=IFCSHAPEREPRESENTATION(#2,'Body','MappedRepresentation',(#1005));","#1001=IFCREPRESENTATIONMAP(#45,#1002);","#1002=IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#48));","#1003=IFCDIRECTION((0.,-1.,0.));","#1004=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,#1003,#47,1.,$);","#1005=IFCMAPPEDITEM(#1001,#1004);"].join("\n");
 const changed=source.replace(before,after);expect(changed).not.toEqual(source);
 const snapshot=await parseIfc4x3Step(changed),{resolveIfc4x3TypeRepresentations}=await import("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts"),{Matrix4}=await import("three");
 const leaves=(await resolveIfc4x3TypeRepresentations(snapshot,43n)).artifact!,leaf=leaves.find((row:{entityId:bigint})=>row.entityId===48n)!;
 expect(new Matrix4().fromArray(leaf.frame).determinant()).toBeLessThan(0);
 const {owner}=await witness(changed);expect(owner).toBeUndefined();
});
test("a second type with a different map and the same face set is refused",async()=>{
 const source=await makePositiveSolidFixture(),anchor="#46=IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#48));";
 const extra=["#1001=IFCBOILERTYPE('1AAAAAAAAAAAAAAAAAAAAA',$,'shared item',$,$,$,(#1003),$,$,.NOTDEFINED.);","#1002=IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#48));","#1003=IFCREPRESENTATIONMAP(#45,#1002);"].join("\n");
 const changed=source.replace(anchor,anchor+"\n"+extra);expect(changed).not.toEqual(source);
 const {owner}=await witness(changed);expect(owner).toBeUndefined();
});

test("surface style with an undeclared select member is refused",async()=>{
 const source=await makePositiveSolidFixture(),changed=source.replace("#52=IFCSURFACESTYLE($,.POSITIVE.,(#54,#55));","#52=IFCSURFACESTYLE($,.POSITIVE.,(#54,#55,#47));");
 expect(changed).not.toEqual(source);const {owner}=await witness(changed);expect(owner).toBeUndefined();
});

test("nonidentity representation origin is refused by the identity-only scope",async()=>{
 const source=await makePositiveSolidFixture(),changed=source.replace("#47=IFCCARTESIANPOINT((0.,0.,0.));","#47=IFCCARTESIANPOINT((1.,0.,0.));");
 expect(changed).not.toEqual(source);const {owner}=await witness(changed);expect(owner).toBeUndefined();
});

test("rounded-zero nonidentity origin is refused by the exact identity scope",async()=>{
 const source=await makePositiveSolidFixture(),changed=source.replace("#47=IFCCARTESIANPOINT((0.,0.,0.));","#47=IFCCARTESIANPOINT((1.E-325,0.,0.));");
 expect(changed).not.toEqual(source);const {owner}=await witness(changed);expect(owner).toBeUndefined();
});
