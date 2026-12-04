import {strict as assert} from "node:assert";
import {OBJLoader} from "three/examples/jsm/loaders/OBJLoader.js";
import type {BufferGeometry,Mesh} from "three";

type Point=[number,number,number];
type Triangle=[Point,Point,Point];
export type SceneRow={id:string;meshId:string;positions:number[];indices:number[]};
const order=(a:Point,b:Point)=>a[0]-b[0]||a[1]-b[1]||a[2]-b[2];
const triangles=(bytes:Uint8Array):Triangle[]=>{
 const geometries:BufferGeometry[]=[];
 new OBJLoader().parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)).traverse(node=>{if((node as Mesh).isMesh)geometries.push((node as Mesh).geometry);});
 const result:Triangle[]=[];
 for(const geometry of geometries){const positions=geometry.getAttribute("position"),indices=geometry.getIndex();assert.ok(positions&&positions.itemSize===3);const count=indices?indices.count:positions.count;assert.equal(count%3,0);
  for(let i=0;i<count;i+=3){const points:Point[]=[];for(let j=0;j<3;j++){const index=indices?indices.getX(i+j):i+j;assert.ok(Number.isInteger(index)&&index>=0&&index<positions.count);const point:Point=[positions.getX(index),positions.getY(index),positions.getZ(index)];assert.ok(point.every(Number.isFinite));points.push(point);}result.push(points as Triangle);}}
 assert.ok(result.length>0,"OBJ has no triangles");return result;
};

type Point2 = [number, number];
const cross2 = (a:Point2,b:Point2,c:Point2) => (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
const polygonArea = (p:Point2[]) => Math.abs(p.reduce((sum,a,i)=>{const b=p[(i+1)%p.length]!;return sum+a[0]*b[1]-a[1]*b[0];},0))/2;
function intersectionArea(subject:Point2[],clip:Point2[]):number {
 let polygon=subject;const sign=Math.sign(cross2(clip[0]!,clip[1]!,clip[2]!));
 for(let i=0;i<3;i++){
  const a=clip[i]!,b=clip[(i+1)%3]!,input=polygon;polygon=[];
  for(let j=0;j<input.length;j++){
   const from=input[j]!,to=input[(j+1)%input.length]!,d1=sign*cross2(a,b,from),d2=sign*cross2(a,b,to);
   if(d1>=0)polygon.push(from);
   if((d1<0&&d2>0)||(d1>0&&d2<0)){const t=d1/(d1-d2);polygon.push([from[0]+t*(to[0]-from[0]),from[1]+t*(to[1]-from[1])]);}
  }
 }
 return polygonArea(polygon);
}

/** 📦️ Verifies complete nonoverlapping coverage of an axis-aligned cube regardless of triangulation. */
export function inspectCuboidSurface(bytes:Uint8Array,low:number,high:number){
 assert.ok(Number.isFinite(low)&&Number.isFinite(high)&&high>low);
 const extent=high-low,tolerance=1e-5*Math.max(1,extent),area=extent*extent,areaTolerance=area*1e-5;
 const faces=Array.from({length:6},()=>[] as Point2[][]);
 for(const triangle of triangles(bytes)){
  assert.ok(triangle.every(point=>point.every(value=>value>=low-tolerance&&value<=high+tolerance)),"point outside STEP box");
  const candidates:number[]=[];
  for(let axis=0;axis<3;axis++)for(let side=0;side<2;side++)if(triangle.every(point=>Math.abs(point[axis]!-(side?high:low))<=tolerance))candidates.push(axis*2+side);
  assert.equal(candidates.length,1,"triangle is not on exactly one box face");
  const face=candidates[0]!,axis=Math.floor(face/2),projected=triangle.map(point=>[point[(axis+1)%3]!,point[(axis+2)%3]!] as Point2);
  assert.ok(polygonArea(projected)>areaTolerance*1e-3,"degenerate STEP face triangle");faces[face]!.push(projected);
 }
 for(const face of faces){
  assert.ok(face.length>0,"missing STEP box face");
  const total=face.reduce((sum,t)=>sum+polygonArea(t),0);assert.ok(Math.abs(total-area)<=areaTolerance,"STEP box face area differs");
  for(let i=0;i<face.length;i++)for(let j=i+1;j<face.length;j++)assert.ok(intersectionArea(face[i]!,face[j]!)<=areaTolerance*1e-2,"overlapping STEP face triangles");
 }
 return {faces:faces.length,triangles:faces.reduce((sum,face)=>sum+face.length,0),bounds:[low,high]};
}

function orderedTriangles(bytes: Uint8Array): Triangle[] {
  return triangles(bytes)
    .map(triangle => triangle.sort(order))
    .sort((a, b) => order(a[0], b[0]) || order(a[1], b[1]) || order(a[2], b[2]));
}

/** 🧭️ Checks the opposite use of each edge in a closed OBJ mesh parsed by Three.js. */
export function inspectObjWinding(bytes: Uint8Array) {
  const edges = new Map<string, { uses: number; direction: number }>();
  const faces = triangles(bytes);
  for (const [a, b, c] of faces) {
    for (const [from, to] of [[a, b], [b, c], [c, a]] as const) {
      const direction = order(from, to);
      assert.notEqual(direction, 0, "OBJ contains a collapsed edge");
      const key = direction < 0 ? `${from};${to}` : `${to};${from}`;
      const edge = edges.get(key) ?? { uses: 0, direction: 0 };
      edge.uses++;
      edge.direction += Math.sign(direction);
      edges.set(key, edge);
    }
  }
  const uses = [...edges.values()];
  return {
    triangles: faces.length,
    edges: edges.size,
    nonTwoUse: uses.filter(edge => edge.uses !== 2).length,
    sameDirection: uses.filter(edge => edge.uses === 2 && edge.direction !== 0).length,
  };
}
export const renderedObj=(row:SceneRow)=>{assert.equal(row.positions.length%3,0);assert.equal(row.indices.length%3,0);assert.ok(row.positions.length>=9&&row.indices.length>=3);assert.ok(row.positions.every(Number.isFinite));const vertices=row.positions.length/3;assert.ok(row.indices.every(index=>Number.isInteger(index)&&index>=0&&index<vertices));const lines:string[]=[];for(let i=0;i<row.positions.length;i+=3)lines.push(`v ${row.positions[i]} ${row.positions[i+1]} ${row.positions[i+2]}`);for(let i=0;i<row.indices.length;i+=3)lines.push(`f ${row.indices[i]!+1} ${row.indices[i+1]!+1} ${row.indices[i+2]!+1}`);return new TextEncoder().encode(lines.join("\n")+"\n");};
const vertexOrders = [
  [0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0],
] as const;

function samePoint(left: Point, right: Point): boolean {
  return left.every((x, axis) => {
    const y = right[axis]!;
    return Math.abs(x - y) <= 1e-5 * Math.max(1, Math.abs(x), Math.abs(y));
  });
}

function sameTriangle(left: Triangle, right: Triangle): boolean {
  return vertexOrders.some(order => left.every((point, index) => samePoint(point, right[order[index]!]!)));
}

export function compareTriangles(left: Uint8Array, right: Uint8Array): number {
  const expected = orderedTriangles(left), actual = orderedTriangles(right);
  assert.equal(expected.length, actual.length, "round-trip triangle count differs");
  if (expected.every((triangle, index) => sameTriangle(triangle, actual[index]!))) return expected.length;

  const actualForExpected = new Int32Array(expected.length).fill(-1);
  const expectedForActual = new Int32Array(actual.length).fill(-1);
  for (let index = 0; index < expected.length; index++) {
    const from = new Int32Array(actual.length).fill(-1);
    const search = [index];
    let available = -1;
    for (let cursor = 0; cursor < search.length && available === -1; cursor++) {
      const current = search[cursor]!;
      for (let candidate = 0; candidate < actual.length; candidate++) {
        if (from[candidate] !== -1 || !sameTriangle(expected[current]!, actual[candidate]!)) continue;
        from[candidate] = current;
        const assigned = expectedForActual[candidate]!;
        if (assigned === -1) {
          available = candidate;
          break;
        }
        search.push(assigned);
      }
    }
    assert.ok(available !== -1, `round-trip triangle ${index} lacks a distinct matching triangle`);
    while (available !== -1) {
      const current = from[available]!;
      const displaced = actualForExpected[current]!;
      actualForExpected[current] = available;
      expectedForActual[available] = current;
      available = displaced;
    }
  }
  return expected.length;
}
