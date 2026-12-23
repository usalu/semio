import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { Mesh } from "three";
import { assertBoxFilletSurfaceV1 } from "./📐️fillet-surface.ts";

/** 📐️ Verifies the downloaded Box Fillet OBJ against its authored geometry. */
export function verifyBoxFilletObjV1({ filename, content }: { filename: string; content: Uint8Array }): void {
  if (!filename.toLowerCase().endsWith(".obj")) throw new Error("Expected an OBJ download");
  const group = new OBJLoader().parse(new TextDecoder("utf-8", { fatal: true }).decode(content));
  const positions: number[] = [];
  group.traverse(node => {
    if (!(node instanceof Mesh)) return;
    for (const value of node.geometry.getAttribute("position").array) positions.push(value);
    node.geometry.dispose();
  });
  assertBoxFilletSurfaceV1(positions);
}
