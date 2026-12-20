import { readFileSync } from "node:fs";
import { expect, test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { Mesh } from "three";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";
import { STLExporter } from "three/examples/jsm/exporters/STLExporter.js";
import cases from "./📐️stl-cases.json" with { type: "json" };
import { verifyBoxFilletStlV1 } from "./📐️stl.ts";

for (const row of cases.cases) test(row.id, () => {
  const geometry = new RoundedBoxGeometry(2, 2, 2, row.kind === "coarse" ? 2 : 24, row.kind === "volume" ? 0.3 : 0.15);
  geometry.translate(row.kind === "bounds" ? 2 : 1, 1, 1);
  if (row.kind === "degenerate") geometry.scale(0, 0, 0);
  const mesh = new Mesh(geometry);
  let text = row.kind === "empty" ? "solid empty\nendsolid empty\n" : new STLExporter().parse(mesh);
  if (row.kind === "missing") text = (text as string).replace(/\s*facet normal[\s\S]*?endfacet/, "");
  let content = new TextEncoder().encode(text as string);
  if (row.kind === "binary") {
    const binary = new STLExporter().parse(mesh, { binary: true });
    const padded = new Uint8Array(binary.byteLength + 7);
    padded.set(new Uint8Array(binary.buffer, binary.byteOffset, binary.byteLength), 3);
    content = padded.subarray(3, 3 + binary.byteLength);
  }
  const input = { filename: row.kind === "extension" ? "fillet.obj" : "fillet.stl", content };
  if (row.valid) expect(() => verifyBoxFilletStlV1(input)).not.toThrow();
  else expect(() => verifyBoxFilletStlV1(input)).toThrow();
  geometry.dispose();
});

test("radius follows the authored example", () => {
  const source = readFileSync(new URL("../../../../../../../🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/📐️box-fillet-preview/🖼️assets/📐️box-fillet-preview/🗣️.dsl.semio", import.meta.url), "utf8");
  const radius = /input-slider id="radius"[^\n]*? value=([0-9.]+)/.exec(source);
  expect(Number(radius?.[1])).toBe(cases.radius);
});
