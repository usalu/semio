import { expect, test } from "bun:test";
import { Color, ShaderLib } from "three";
import { buildMeshVisuals, disposeMeshVisuals } from "../../🔺️mesh-geometry-and-appearance/🟦️.ts";
import fixture from "./stroke-emissive.json";

for (const row of fixture) test(row.name, () => {
  const visuals = buildMeshVisuals({ id: "sample", material: { baseColor: row.base, emissive: row.emissive, emissiveStrength: row.strength }, data: { positions: [0,0,0,1,0,0], indices: [0,1], mode: row.mode, colors: [...row.vertex,1,...row.vertex,1] } } as never);
  try {
    const material = visuals.appearance!.materials[0]!;
    const shader = { uniforms: {}, vertexShader: "", fragmentShader: ShaderLib[row.mode === "points" ? "points" : "basic"].fragmentShader };
    material.onBeforeCompile(shader as never, {} as never);
    const uniform = (shader.uniforms as Record<string,{ value: Color }>).worldStrokeEmissive;
    expect(uniform).toBeDefined();
    const oracle = new Color().fromArray(row.base).multiply(new Color().fromArray(row.vertex)).add(new Color().fromArray(row.emissive).multiplyScalar(row.strength));
    const actual = (material as { color: Color }).color.clone().multiply(new Color().fromArray(row.vertex)).add(uniform!.value);
    expect(actual.toArray()).toEqual(oracle.toArray());
    expect(shader.fragmentShader).toContain("#include <color_fragment>\n  diffuseColor.rgb += worldStrokeEmissive;");
  } finally { disposeMeshVisuals(visuals); }
});


test("unlit extension ignores the fallback emissive factor", () => {
  const visuals = buildMeshVisuals({ id: "sample", material: { baseColor: [0.2,0.3,0.4,1], unlit: true, emissive: [1,1,1] }, data: { positions: [0,0,0,1,0,0], indices: [0,1], mode: "lines" } } as never);
  try {
    const material = visuals.appearance!.materials[0]!;
    const shader = { uniforms: {}, vertexShader: "", fragmentShader: ShaderLib.basic.fragmentShader };
    material.onBeforeCompile(shader as never, {} as never);
    expect((shader.uniforms as Record<string,unknown>).worldStrokeEmissive).toBeUndefined();
    expect((material as { color: Color }).color.toArray()).toEqual([0.2,0.3,0.4]);
  } finally { disposeMeshVisuals(visuals); }
});
