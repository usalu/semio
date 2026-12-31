/** 🧊 Gives DOM-backed scene tests the Three.js fields used by group and mesh refs. */
import { DirectionalLight, Group, Mesh } from "three";
import { beforeEach, vi } from "vitest";

beforeEach(() => {
  const create = document.createElement.bind(document);
  const elements = vi.spyOn(document, "createElement").mockImplementation((name: string, options?: ElementCreationOptions) => {
    const element = create(name, options);
    if (name === "group" || name === "mesh" || name === "directionalLight") {
      const object = name === "mesh" ? new Mesh() : name === "directionalLight" ? new DirectionalLight() : new Group();
      Object.assign(element, {
        userData: object.userData,
        matrix: object.matrix,
        position: object.position,
        scale: object.scale,
        quaternion: object.quaternion,
        updateMatrixWorld: object.updateMatrixWorld.bind(object),
        ...(object instanceof Mesh ? { geometry: object.geometry } : {}),
      });
    }
    return element;
  });
  return () => { elements.mockRestore(); };
});
