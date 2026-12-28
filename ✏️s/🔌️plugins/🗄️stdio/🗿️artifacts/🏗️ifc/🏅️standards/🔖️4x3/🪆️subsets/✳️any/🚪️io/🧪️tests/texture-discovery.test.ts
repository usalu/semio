/** 🗺️ Direct texture-map lookup preserves identity and refuses ambiguous candidates. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {parseIfc4x3Step} from "../step.ts";
import {discoverIfc4x3TextureMaps} from "../texture-discovery.ts";
import {decodeIfc4x3IndexedTextureMap,decodeIfc4x3IndexedTextureMapFromGraph} from "../indexed-uv.ts";
import {IfcGeometryGraph} from "../geometry.ts";
import {decodeIfc4x3PixelTexture,decodeIfc4x3PixelTextureFromGraph} from "../pixel-texture.ts";
import {previewIfc4x3Type} from "../type-preview.ts";
const source=async()=>parseIfc4x3Step(await readFile(new URL("../../🧪️fixtures/official/tessellation-with-pixel-texture.ifc",import.meta.url),"utf8"));
test("direct map identity and corner position correspondence",async()=>{const snapshot=await source(),discovery=await discoverIfc4x3TextureMaps(snapshot,[48n]),uv=await decodeIfc4x3IndexedTextureMap(snapshot,51n),mesh=await previewIfc4x3Type(snapshot,43n);expect(discovery.artifact).toEqual([{itemId:48n,mapId:51n}]);expect(uv.artifact!.positionIndices).toEqual(mesh.artifact![0]!.indices);});
test("multiple candidate maps are refused instead of choosing one",async()=>{const snapshot=await source(),row=structuredClone(snapshot.entities.find(e=>e.id===51n)!);row.id=1000n;snapshot.entities.push(row);const result=await discoverIfc4x3TextureMaps(snapshot,[48n]);expect(result.artifact).toBeUndefined();expect(result.diagnostics[0]!.code).toBe("texture.map-ambiguous");});
test("PnIndex is refused until corner remapping is implemented",async()=>{const snapshot=await source(),row=snapshot.entities.find(e=>e.id===48n)!;row.args[4]={kind:"aggregate",value:[{kind:"integer",value:1n}]};const result=await decodeIfc4x3IndexedTextureMap(snapshot,51n);expect(result.artifact).toBeUndefined();expect(result.fidelity).toBe("unsupported");});
test("discovery respects cancellation",async()=>{await expect(discoverIfc4x3TextureMaps(await source(),[48n],{signal:AbortSignal.abort()})).rejects.toThrow();});

test("discovery bounds its input ID snapshot",async()=>{await expect(discoverIfc4x3TextureMaps(await source(),Array(4097).fill(48n))).rejects.toThrow("4096-item");});

test("graph-owned raw evaluators match public admitted outputs",async()=>{const snapshot=await source(),graph=(await IfcGeometryGraph.capture(snapshot)).artifact!,pixel=await decodeIfc4x3PixelTexture(snapshot,57n),uv=await decodeIfc4x3IndexedTextureMap(snapshot,51n);expect(await decodeIfc4x3PixelTextureFromGraph(graph,57n)).toEqual(pixel);expect(await decodeIfc4x3IndexedTextureMapFromGraph(graph,51n)).toEqual(uv);});
