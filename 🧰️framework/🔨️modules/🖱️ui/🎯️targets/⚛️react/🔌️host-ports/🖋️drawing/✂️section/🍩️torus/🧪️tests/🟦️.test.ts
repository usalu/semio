import { expect, test } from "bun:test";
import Ajv from "ajv";
import * as THREE from "three";
import { cutSection } from "../../../../✂️section-cut/🟦️.ts";
import { sectionTorus } from "../🟦️.ts";
import { Slices } from "../../../⏱️slices/🟦️.ts";
import cases from "./cases.json";
import schema from "./cases.schema.json";

const torus = { frame: { origin: [0,0,0], x: [1,0,0], y: [0,1,0], z: [0,0,1] }, major: 2, minor: 1 } satisfies Parameters<typeof sectionTorus>[3];
const camera = new THREE.OrthographicCamera(-4,4,4,-4,0.1,100); camera.position.z=10; camera.lookAt(0,0,0); camera.updateMatrixWorld(true); camera.updateProjectionMatrix();
const projection = camera.projectionMatrix.clone().multiply(camera.matrixWorldInverse);

test("torus section fixtures conform to their neutral schema", () => expect(new Ajv().compile(schema)(cases)).toBe(true));
for (const fixture of cases) test(fixture.name, async () => {
  const plane = { origin: fixture.origin as [number,number,number], normal: fixture.normal as [number,number,number] };
  const geometry = new THREE.TorusGeometry(2,1,64,96), positions=geometry.getAttribute("position"), indices=geometry.index!;
  const corners = new Float64Array(indices.count * 3); for(let i=0;i<indices.count;i++) new THREE.Vector3().fromBufferAttribute(positions,indices.getX(i)).toArray(corners,i*3);
  const model = cutSection(plane,corners,new Int32Array(indices.count/3)); geometry.dispose();
  const body = model.bodies[0] ?? { body:0,face:0,loops:[],open:[],lines:[],triangles:[],slot:0,material:0 };
  const view = { section:plane,model:{section:{frame:{normal:plane.normal},tolerance:model.tolerance}},width:800,height:800,slices:new Slices() } as never;
  const actual = await sectionTorus(view,projection,body as never,torus,new THREE.Matrix4());
  expect(Boolean(actual)).toBe(fixture.accepted);
  if(!actual) return;
  expect(actual.loops).toHaveLength(2); expect(actual.triangles.length).toBeGreaterThan(20);
  const radii=actual.loops.map(loop=>loop.reduce((sum,p)=>sum+Math.hypot(p[0],p[1]),0)/loop.length).sort((a,b)=>a-b);
  const spread=Math.sqrt(1-fixture.origin[2]!**2); expect(radii[0]).toBeCloseTo(2-spread,6); expect(radii[1]).toBeCloseTo(2+spread,6);
  for(const triangle of actual.triangles) for(const point of triangle) expect(point[2]).toBeCloseTo(fixture.origin[2]!,8);
});

test("declines mismatched topology and nonparallel cuts", async () => {
  const body = {body:0,face:0,slot:0,material:0,loops:[],open:[],lines:[],triangles:[]};
  const view = {section:{origin:[0,0,0],normal:[1,0,1]},model:{section:{frame:{normal:[1,0,1]},tolerance:1e-6}},width:800,height:800,slices:new Slices()} as never;
  expect(await sectionTorus(view,projection,body,torus,new THREE.Matrix4())).toBeUndefined();
});

test("preserves the annulus under a sheared affine placement", async () => {
  const matrix = new THREE.Matrix4().set(1.4,0.3,0,0.4, 0,0.8,0,-0.2, 0,0,1.2,0.3, 0,0,0,1);
  const geometry = new THREE.TorusGeometry(2,1,64,96), positions = geometry.getAttribute("position"), indices = geometry.index!;
  const corners = new Float64Array(indices.count * 3);
  for (let i=0;i<indices.count;i++) new THREE.Vector3().fromBufferAttribute(positions,indices.getX(i)).applyMatrix4(matrix).toArray(corners,i*3);
  geometry.dispose();
  const plane = {origin:[0,0,0.3] as [number,number,number],normal:[0,0,1] as [number,number,number]};
  const cut = cutSection(plane,corners,new Int32Array(indices.count/3));
  const view = {section:plane,model:{section:{frame:{normal:plane.normal},tolerance:cut.tolerance}},width:800,height:800,slices:new Slices()} as never;
  const result = await sectionTorus(view,projection,cut.bodies[0] as never,torus,matrix);
  expect(result?.loops).toHaveLength(2);
  const inverse = matrix.clone().invert();
  for (const [index, loop] of result!.loops.entries()) for (const point of loop) {
    const local = new THREE.Vector3(...point).applyMatrix4(inverse);
    expect(local.z).toBeCloseTo(0,8);
    expect(Math.hypot(local.x,local.y)).toBeCloseTo(index === 0 ? 3 : 1,6);
  }
});


test("declines a section outside the near clipping plane", async () => {
  const plane = { normal: [0,0,1], origin: [0,0,0] };
  const view = { section: plane, model: { section: { frame: plane } }, width: 800, height: 800, slices: new Slices() } as never;
  const loop = (radius: number) => Array.from({ length: 16 }, (_, i) => [radius * Math.cos(i * Math.PI / 8), radius * Math.sin(i * Math.PI / 8), 0] as const);
  const body = {body:0,face:0,slot:0,material:0,loops:[loop(1),loop(3)],open:[],lines:[],triangles:[]};
  const behind = new THREE.Matrix4().makeTranslation(0,0,-10);
  expect(await sectionTorus(view,behind,body,torus,new THREE.Matrix4())).toBeUndefined();
});
