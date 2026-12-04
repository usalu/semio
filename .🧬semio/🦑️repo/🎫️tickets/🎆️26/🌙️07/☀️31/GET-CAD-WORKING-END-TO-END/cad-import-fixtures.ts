/** 🧊️ A closed tetrahedron in binary STL, with four consistently wound faces. */
export function tetrahedronStl(): Uint8Array {
  const vertices = [[0, 0, 0], [1000, 0, 0], [0, 1000, 0], [0, 0, 1000]];
  const faces = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
  const bytes = new Uint8Array(84 + faces.length * 50);
  const view = new DataView(bytes.buffer);
  view.setUint32(80, faces.length, true);
  for (const [face, triangle] of faces.entries()) for (const [corner, index] of triangle.entries()) for (let axis = 0; axis < 3; axis++) view.setFloat32(84 + face * 50 + 12 + corner * 12 + axis * 4, vertices[index]![axis]!, true);
  return bytes;
}

/** 🧭️ Selects the geometry cases owned by the full, positive, and single-format journeys. */
export const cadGeometryScenarioIncludes = (scenario: string | undefined, kind: "obj" | "step" | "stl") => !scenario || scenario === "positive" || scenario === kind || scenario === "managed" && kind !== "obj";

/** 🚫️ Selects refused and cancelled picker cases for a journey. */
export const cadNegativeScenarioIncludes = (scenario: string | undefined, kind: "dwg" | "unknown" | "oversize" | "cancel") => !scenario || scenario === "managed" || scenario === kind;

/** 📍️ Managed acceptance always selects the known repository STEP box. */
export const cadUsesDefaultStepFixture = (scenario: string | undefined, override: string | undefined) => scenario === "managed" || !override;

/** 📤️ Selects the complete same-session export witness for full and managed journeys. */
export const cadExportScenarioIncludes = (scenario: string | undefined) => !scenario || scenario === "managed";
