import { expect, test } from "bun:test";
import { Sphere, Triangle, Vector3 } from "three";
import { generateSphereCavities, type SphereCutSphere } from "./🟦️.ts";
import cases from "./cavities-cases.json";

for (const fixture of cases) test(fixture.name, () => {
  const subject = fixture.subject as SphereCutSphere, cutters = fixture.cutters as SphereCutSphere[];
  const generator = generateSphereCavities(subject,cutters,{ maxAngle: Math.PI/12,maxTriangles: 200000 });
  let step = generator.next(), progress = 0;
  while (!step.done) { expect(step.value.completedRings).toBeGreaterThanOrEqual(progress); progress=step.value.completedRings; step=generator.next(); }
  const mesh=step.value; expect(mesh.cutterIndices).toHaveLength(cutters.length);
  const shapes=[subject,...cutters], groups=[mesh.subjectIndices,...mesh.cutterIndices];
  for (const [index, indices] of groups.entries()) {
    const shape=shapes[index]!, centre=new Vector3(...shape.center).sub(new Vector3(...subject.center)), sphere=new Sphere(centre,shape.radius);
    const point=(i: number)=>new Vector3(...mesh.positions.slice(i*3,i*3+3) as [number,number,number]);
    for (let i=0;i<indices.length;i+=3) {
      const a=point(indices[i]!), b=point(indices[i+1]!), c=point(indices[i+2]!);
      expect(Math.abs(sphere.distanceToPoint(a))).toBeLessThan(1e-10);
      const normal=new Triangle(a,b,c).getNormal(new Vector3()), radial=a.clone().add(b).add(c).multiplyScalar(1/3).sub(centre);
      expect(normal.dot(radial)*(index ? -1 : 1)).toBeGreaterThan(0);
    }
  }
  const overlap=[cutters[0]!,{ ...cutters[1]!, center: cutters[0]!.center }];
  expect(()=>generateSphereCavities(subject,overlap,{ maxAngle: Math.PI/12,maxTriangles: 200000 }).next()).toThrow();
});
