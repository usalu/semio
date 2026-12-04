import {test} from "bun:test";
import {strict as assert} from "node:assert";
import fixture from "./cad-export-fixture.json";
import reordered from "./cad-roundtrip-order-fixture.json";
import {compareTriangles,inspectObjWinding,renderedObj} from "./cad-roundtrip-geometry.ts";

const obj=new TextEncoder().encode(fixture.obj);
const row={id:"fixture",meshId:"fixture",positions:[0,0,0,1,0,0,0,1,0],indices:[2,1,0]};

test("the OBJ triangle comparison accepts equivalent reversed winding",()=>{
  assert.equal(compareTriangles(obj,renderedObj(row)),1);
});

test("the OBJ triangle comparison rejects changed vertices",()=>{
  const changed={...row,positions:[0,0,0,1,0,0,0,0.5,0]};
  assert.throws(()=>compareTriangles(obj,renderedObj(changed)),/round-trip triangle/);
});

test("rendered OBJ evidence rejects an out-of-range index",()=>{
  assert.throws(()=>renderedObj({...row,indices:[0,1,4]}));
});

test("the OBJ triangle comparison tolerates numeric tie reordering without losing the multiset",()=>{
  const encode=(text:string)=>new TextEncoder().encode(text);
  assert.equal(compareTriangles(encode(reordered.exported),encode(reordered.imported)),2);
});

test("the OBJ triangle comparison cannot reuse a triangle to hide a lost face",()=>{
  const encode=(text:string)=>new TextEncoder().encode(text);
  const duplicate=reordered.imported.replace("f 1 2 3", "f 6 5 4");
  assert.throws(()=>compareTriangles(encode(reordered.exported),encode(duplicate)),/lacks a distinct matching triangle/);
});

test("the OBJ winding oracle distinguishes a closed shell from a flipped face", () => {
  const positions = [0,0,0,1,0,0,0,1,0,0,0,1];
  const indices = [0,2,1,0,1,3,1,2,3,2,0,3];
  const coherent = { ...row, positions, indices };
  assert.deepEqual(inspectObjWinding(renderedObj(coherent)), { triangles: 4, edges: 6, nonTwoUse: 0, sameDirection: 0 });
  const incoherent = { ...coherent, indices: [0,1,2,...indices.slice(3)] };
  assert.deepEqual(inspectObjWinding(renderedObj(incoherent)), { triangles: 4, edges: 6, nonTwoUse: 0, sameDirection: 3 });
});
