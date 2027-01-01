/** 🧪 Joins source-exact closed geometry, represented winding and a current texture map. */
import {expect,test} from "bun:test";
import {makePositiveSolidFixture} from "./ifc-positive-solid-fixture.ts";
import {ownsPositiveTexture,positiveTexturePixels,provePositiveTypeTexture} from "./ifc-positive-preview-proof.ts";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {previewIfc4x3Type} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";

async function represented(source:string){
 const snapshot=await parseIfc4x3Step(source);
 const preview=await previewIfc4x3Type(snapshot,43n);
 const mesh=preview.artifact?.find(row=>row.entityId===48n);
 if(!mesh)throw Error("Expected the authored cube type mesh");
 return mesh;
}
const fresh=()=>({signal:new AbortController().signal,isCurrent:()=>true});

test("positive texture authority is issued only for its actual source-linked represented mesh",async()=>{
 const source=await makePositiveSolidFixture(),mesh=await represented(source),authority=await provePositiveTypeTexture(source,mesh,fresh());
 expect(authority?.itemId).toBe(48n);
 expect(authority?.textureMapId).toBe(51n);
 expect(authority?.textureId).toBe(57n);
 expect(ownsPositiveTexture(authority!,mesh,51n,57n)).toBe(true);
 expect(ownsPositiveTexture({...authority!},mesh,51n,57n)).toBe(false);
 expect(ownsPositiveTexture(authority!,{...mesh},51n,57n)).toBe(false);
 expect(ownsPositiveTexture(authority!,mesh,51n,58n)).toBe(false);
});

test("changed represented geometry or a superseded source cannot reuse a positive authority",async()=>{
 const source=await makePositiveSolidFixture(),mesh=await represented(source),guard=fresh();
 const authority=await provePositiveTypeTexture(source,mesh,guard);
 const value=mesh.positions[0]![0];
 mesh.positions[0]![0]+=0.125;
 expect(ownsPositiveTexture(authority!,mesh,51n,57n)).toBe(false);
 expect(await provePositiveTypeTexture(source,mesh,guard)).toBeUndefined();
 mesh.positions[0]![0]=value;
 expect(ownsPositiveTexture(authority!,mesh,51n,57n)).toBe(false);
 let generation=1;
 const live=await provePositiveTypeTexture(source,mesh,{signal:guard.signal,isCurrent:()=>generation===1});
 expect(live?.isCurrent()).toBe(true);
 generation++;
 expect(live?.isCurrent()).toBe(false);
});

test("an ordinary both-sided style and the invalid declared-closed boiler acquire no positive-only authority",async()=>{
 const source=await makePositiveSolidFixture(),both=source.replace(".POSITIVE.",".BOTH.");
 expect(await provePositiveTypeTexture(both,await represented(both),fresh())).toBeUndefined();
 const boiler=await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/tessellation-with-pixel-texture.ifc").text();
 expect(await provePositiveTypeTexture(boiler,await represented(boiler),fresh())).toBeUndefined();
});

test("positive texture UV and pixels are frozen witnesses for the captured source",async()=>{
 const source=await makePositiveSolidFixture(),mesh=await represented(source),guard=fresh();
 const owner=(await provePositiveTypeTexture(source,mesh,guard))!;
 const payload=positiveTexturePixels(owner,mesh);
 expect(payload?.width).toBe(2);
 expect(payload?.height).toBe(2);
 expect(payload?.rgba).toEqual([255,0,0,255,0,255,0,255,0,0,255,255,255,255,0,255]);
 expect(payload?.corners.slice(0,3)).toEqual([[0,0],[1,1],[1,0]]);
 expect(Object.isFrozen(payload?.corners[0])).toBe(true);
 expect(Object.isFrozen(payload?.rgba)).toBe(true);
 expect(positiveTexturePixels({...owner},mesh)).toBeUndefined();
 expect(positiveTexturePixels(owner,{...mesh})).toBeUndefined();
 const translucent=source.replace('0FF0000FF','0FF000080');
 expect(await provePositiveTypeTexture(translucent,await represented(translucent),guard)).toBeUndefined();
 const shifted=source.replace('IFCTEXTUREVERTEXLIST(((0.,0.)','IFCTEXTUREVERTEXLIST(((-1.,0.)');
 expect(await provePositiveTypeTexture(shifted,await represented(shifted),guard)).toBeUndefined();
});
