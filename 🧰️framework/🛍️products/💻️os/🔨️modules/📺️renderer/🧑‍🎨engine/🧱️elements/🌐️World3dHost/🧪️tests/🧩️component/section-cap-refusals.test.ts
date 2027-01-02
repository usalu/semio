/** 🚫️ A translucent section refuses a wrong cap material or opacity before it changes any pass it already shows. */
import { describe, expect, it } from "vitest";
import { BoxGeometry, Mesh, MeshBasicMaterial, MeshStandardMaterial, Plane, PlaneGeometry, Vector3 } from "three";
import { World3dTranslucentSectionCaps } from "../../📏️modelling/section-translucent-caps.ts";
import law from "./section-cap-refusals.json";

const solid = () => new Mesh(new BoxGeometry(1, 1, 1), new MeshBasicMaterial());
const material = (kind: string) => kind === "basic" ? new MeshBasicMaterial() : new MeshStandardMaterial();
const shown = () => {
  const caps = new World3dTranslucentSectionCaps(new Plane(new Vector3(0, 0, 1), 0));
  caps.sync([{ source: solid(), opacity: 0.5 }], new Mesh(new PlaneGeometry(), new MeshBasicMaterial()));
  return { caps, before: [...caps.group.children] };
};

describe("translucent section cap refusals", () => {
  for (const { name, kinds, refusal } of law.material) it(`${refusal ? "refuses" : "takes"} ${name}`, () => {
    const { caps, before } = shown();
    const materials = kinds.map(material);
    const sync = () => caps.sync([{ source: solid(), opacity: 0.5 }], new Mesh(new PlaneGeometry(), materials.length === 1 ? materials[0]! : materials));
    if (refusal) { expect(sync).toThrow(refusal); expect(caps.group.children).toEqual(before); } else expect(sync).not.toThrow();
    caps.dispose();
  });

  for (const { opacity, refusal } of law.opacity) it(`${refusal ? "refuses" : "takes"} the opacity ${opacity}`, () => {
    const { caps, before } = shown();
    const sync = () => caps.sync([{ source: solid(), opacity: 1 }, { source: solid(), opacity: Number(opacity) }], new Mesh(new PlaneGeometry(), new MeshBasicMaterial()));
    if (refusal) { expect(sync).toThrow(refusal); expect(caps.group.children).toEqual(before); } else expect(sync).not.toThrow();
    caps.dispose();
  });
});
