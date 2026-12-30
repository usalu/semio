/** 🎛️ Proves native IFC4.3 bent reinforcing preview from authored 3D indexed segments. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import "./ifc-swept-indexed-preload.ts";
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const source=await Bun.file(resolve(root,"🧪️fixtures/official/reinforcing-stirrup.ifc")).text();

test("occurrence map reflection preserves outward orientation and mirrors coordinates",async()=>{const plain=await extractIfc4x3Triangles(await parseIfc4x3Step(source)),mut=source.replace("#213= IFCDIRECTION((1.0,0.0,0.0));","#213= IFCDIRECTION((-1.0,0.0,0.0));");expect(mut).not.toBe(source);const reflected=await extractIfc4x3Triangles(await parseIfc4x3Step(mut)),a=plain.artifact.find((x:any)=>x.productId===221n&&x.entityId===206n),b=reflected.artifact.find((x:any)=>x.productId===221n&&x.entityId===206n);expect(a).toBeDefined();expect(b).toBeDefined();expect(b.positions.length).toBe(a.positions.length);expect(b.indices.length).toBe(a.indices.length);for(let i=0;i<a.positions.length;i++){expect(b.positions[i][0]).toBeCloseTo(-a.positions[i][0],12);expect(b.positions[i][1]).toBeCloseTo(a.positions[i][1],12);expect(b.positions[i][2]).toBeCloseTo(a.positions[i][2],12)}for(let i=0;i<a.indices.length;i+=3)expect(b.indices.slice(i,i+3)).toEqual([a.indices[i],a.indices[i+2],a.indices[i+1]])});
