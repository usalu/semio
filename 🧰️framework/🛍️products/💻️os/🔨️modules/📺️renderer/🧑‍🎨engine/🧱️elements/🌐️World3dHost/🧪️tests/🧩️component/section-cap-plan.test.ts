/** 🫥️ A solid faded out completely never reaches the caps, which refuse an opacity of zero. */
import { describe, expect, it } from "vitest";
import { BoxGeometry, Group, Mesh, MeshBasicMaterial, Plane, PlaneGeometry, Scene, Vector3 } from "three";
import { world3dTranslucentSectionPlan } from "../../📏️modelling/🟦️.tsx";
import { World3dTranslucentSectionCaps } from "../../📏️modelling/section-translucent-caps.ts";
import law from "./section-cap-plan.json";

describe("translucent section plan", () => {
  for (const { name, opacities, capped } of law.cases) it(name, () => {
    const scene = new Scene();
    const solids = opacities.map(opacity => new Mesh(new BoxGeometry(1, 1, 1), new MeshBasicMaterial({ transparent: true, opacity })));
    scene.add(...solids);
    const plan = world3dTranslucentSectionPlan(solids, scene, new Group(), () => {});
    expect(plan?.entries.map(({ opacity }) => opacity) ?? null).toEqual(capped);
    if (!plan) return;
    expect([...plan.sources]).toEqual(solids);
    const caps = new World3dTranslucentSectionCaps(new Plane(new Vector3(0, 0, 1), 0));
    expect(() => caps.sync(plan.entries, new Mesh(new PlaneGeometry(), new MeshBasicMaterial()))).not.toThrow();
    caps.dispose();
  });
});
