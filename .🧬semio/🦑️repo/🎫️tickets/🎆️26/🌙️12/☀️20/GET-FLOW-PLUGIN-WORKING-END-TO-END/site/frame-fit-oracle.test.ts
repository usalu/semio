import { test, expect } from "bun:test";
import Ajv from "ajv";
import { OrthographicCamera, Vector3 } from "three";
import schema from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🪀️widgets/🧰️kit/📷️fit-cursor/🧬️schema/🔣️.json" with { type:"json" };
import fixture from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🪀️widgets/🧰️kit/📷️fit-cursor/🧪️tests/🔣️.json" with { type:"json" };

test("shared fit cases agree with orthographic projection", () => {
  expect(new Ajv().validate(schema,fixture)).toBe(true);
  for (const row of fixture.cases) {
    const [x0,y0,x1,y1]=[Math.min(row.geometry[0]!,row.text[0]!),Math.min(row.geometry[1]!,row.text[1]!),Math.max(row.geometry[2]!,row.text[2]!),Math.max(row.geometry[3]!,row.text[3]!)];
    const [width,height]=row.viewport as [number,number], availableX=width-2*row.padding,availableY=height-2*row.padding;
    const maximum=Math.min((x1>x0?availableX/(x1-x0):Infinity),(y1>y0?availableY/(y1-y0):Infinity),32);
    if(row.outcome === "overflow") { expect(maximum).toBeLessThan(0.05);continue; }
    const zoom=Math.min(32,maximum)*0.999;
    const camera=new OrthographicCamera(-width/2,width/2,height/2,-height/2,0.1,10);
    camera.position.set((x0+x1)/2,(y0+y1)/2,1);camera.zoom=zoom;camera.updateProjectionMatrix();camera.updateMatrixWorld();
    for (const x of [x0,x1]) for(const y of [y0,y1]) {
      const point=new Vector3(x,y,0).project(camera);
      expect(Math.abs(point.x)).toBeLessThanOrEqual(1-2*row.padding/width+1e-8);
      expect(Math.abs(point.y)).toBeLessThanOrEqual(1-2*row.padding/height+1e-8);
    }
  }
});
