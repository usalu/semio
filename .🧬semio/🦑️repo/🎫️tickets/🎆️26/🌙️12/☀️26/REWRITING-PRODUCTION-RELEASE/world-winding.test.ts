import { test, expect } from "bun:test";
import { Matrix4 } from "three";
test("orientation of column-major model transforms agrees with Three.js", () => {
  for (const scale of [[1,1,1],[-1,1,1],[-1,-1,1],[1,1,0],[2,-3,4]]) {
    const m = new Matrix4().makeRotationZ(0.7).multiply(new Matrix4().makeScale(...scale as [number,number,number]));
    m.setPosition(2,3,4);
    const [a,b,c,,d,e,f,,g,h,i] = m.elements;
    expect(a!*(e!*i!-f!*h!)-d!*(b!*i!-c!*h!)+g!*(b!*f!-c!*e!) < 0).toBe(m.determinant() < 0);
  }
});
