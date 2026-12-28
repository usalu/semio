/** 🧭️ IFC indexed UV coordinates remain in their authored domain. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {Vector2} from "three";
import expected from "./indexed-uv-cases.json";
import {parseIfc4x3Step} from "../step.ts";
import {decodeIfc4x3IndexedTextureMap} from "../indexed-uv.ts";
const source=async()=>parseIfc4x3Step(await readFile(new URL("../../🧪️fixtures/official/tessellation-with-pixel-texture.ifc",import.meta.url),"utf8"));
test("official indexed UVs retain map identity, cardinality and corner order",async()=>{
 const snapshot=await source(),before=structuredClone(snapshot),out=await decodeIfc4x3IndexedTextureMap(snapshot,BigInt(expected.map));expect(out.artifact).toBeDefined();const uv=out.artifact!;
 expect([uv.mapId,uv.targetId,uv.textureId,uv.uvListId]).toEqual([51n,48n,57n,53n]);expect(uv.coordinates).toHaveLength(expected.vertices);expect(uv.indices).toHaveLength(expected.triangles*3);expect(uv.indices.slice(0,9)).toEqual([0,3,2,37,53,36,37,54,53]);expect(uv.transformId).toBe(58n);expect(uv.coordinates.slice(0,3)).toEqual([[0.5,0.5],[0.5,0.5],[1,0.5]]);expect(new Vector2(...uv.coordinates[0]!).toArray()).toEqual(expected.firstUV);expect(out.diagnostics[0]!.code).toBe("texture.mapping-unresolved");expect(snapshot).toEqual(before);
});
test("UV map cancellation propagates",async()=>{await expect(decodeIfc4x3IndexedTextureMap(await source(),51n,{signal:AbortSignal.abort()})).rejects.toThrow();});

test("invalid UV indices and cardinality refuse without partial output",async()=>{
 const snapshot=await source(),map=snapshot.entities.find(row=>row.id===51n)!,rows=map.args[3];if(rows?.kind!=="aggregate"||rows.value[0]?.kind!=="aggregate")throw Error("fixture shape");const original=rows.value[0].value[0]!;rows.value[0].value[0]={kind:"integer",value:71n};let out=await decodeIfc4x3IndexedTextureMap(snapshot,51n);expect(out.fidelity).toBe("unsupported");expect(out.artifact).toBeUndefined();rows.value[0].value[0]=original;rows.value.pop();out=await decodeIfc4x3IndexedTextureMap(snapshot,51n);expect(out.fidelity).toBe("unsupported");expect(out.artifact).toBeUndefined();
});
