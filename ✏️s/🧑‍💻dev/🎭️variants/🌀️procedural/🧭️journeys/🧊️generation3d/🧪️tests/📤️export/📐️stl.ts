import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { assertBoxFilletSurfaceV1 } from "./📐️fillet-surface.ts";

/** 📐️ Verifies the downloaded Box Fillet against its authored geometry. */
export function verifyBoxFilletStlV1({ filename, content }: { filename: string; content: Uint8Array }): void {
  if (!filename.toLowerCase().endsWith(".stl") || content.byteLength < 84) throw new Error("Expected a non-empty STL download");
  const bytes = Uint8Array.from(content).buffer;
  let triangles = new DataView(bytes).getUint32(80, true);
  if (bytes.byteLength !== 84 + 50 * triangles) {
    const ascii = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
    const facets = ascii.match(/^\s*facet normal /gm) ?? [];
    const vertices = ascii.match(/^\s*vertex /gm) ?? [];
    if (!ascii.startsWith("solid ") || !/^endsolid\b/m.test(ascii) || !facets.length || vertices.length !== facets.length * 3) throw new Error("Invalid STL facet structure");
    triangles = facets.length;
  }
  const geometry = new STLLoader().parse(bytes);
  try {
    const positions = geometry.getAttribute("position");
    if (!positions || positions.count !== triangles * 3) throw new Error("Invalid STL triangles");
    assertBoxFilletSurfaceV1(positions.array);
  } finally {
    geometry.dispose();
  }
}
