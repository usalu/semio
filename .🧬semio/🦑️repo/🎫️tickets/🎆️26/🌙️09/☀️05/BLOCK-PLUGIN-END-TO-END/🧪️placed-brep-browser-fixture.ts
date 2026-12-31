import { normalizedOriginalModelV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts";
import { iconRenderPort } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx";
import { writeMeshPartsV1, type MeshPartV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🧊️mesh-parts/🟦️.ts";
import type { IconRenderRequest } from "@semio-tech/ui-styling";

export async function provePlacedBrep(bytes: ArrayBuffer) {
  const input = new Uint8Array(bytes);
  const original = URL.createObjectURL(new Blob([input], { type: "model/gltf-binary" }));
  let combined: string | undefined;
  try {
    const parts: MeshPartV1[] = [-6, 6].map((x, index) => ({ name: "placed-" + index, url: original,
      translation: [x, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }));
    const signal = new AbortController().signal;
    const control = { signal, progress: () => {} };
    const exportBlob = await writeMeshPartsV1({ format: "glb", parts },
      { ...control, read: async (url) => new Uint8Array(await (await fetch(url, { signal })).arrayBuffer()) });
    const normalized = await normalizedOriginalModelV1(new File([exportBlob], "placed.glb", { type: "model/gltf-binary" }), 8 * 1024 * 1024, control);
    const expected = new Uint8Array(await exportBlob.arrayBuffer());
    const actual = new Uint8Array(await normalized.arrayBuffer());
    const exact = actual.length === expected.length && actual.every((value, index) => value === expected[index]);
    combined = URL.createObjectURL(normalized);
    const request = {
      width: 240, height: 200, format: "svg",
      camera: { projection: "orthographic", position: [0, -20, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 10 },
      drawing: { background: false },
    } satisfies Omit<IconRenderRequest, "sources" | "assetUrl">;
    const ordered = (await iconRenderPort.render({ ...request, sources: parts.map((part) => ({
      id: part.name, assetUrl: original, transform: { position: part.translation, rotation: part.rotation, scale: part.scale },
    })) }, signal)).svgMarkup!;
    const placed = (await iconRenderPort.render({ ...request, assetUrl: combined }, signal)).svgMarkup!;
    const paths = (svg: string) => {
      const parsed = new DOMParser().parseFromString(svg, "image/svg+xml");
      return [...parsed.querySelectorAll('#visible-lines [data-layer="Placed trim"] path')].map((path) => path.getAttribute("d"));
    };
    const cell = document.createElement("figure");
    cell.innerHTML = placed;
    document.body.append(cell);
    return { exact, direct: paths(ordered), exported: paths(placed), width: cell.querySelector("svg")?.getBoundingClientRect().width };
  } finally {
    if (combined) URL.revokeObjectURL(combined);
    URL.revokeObjectURL(original);
  }
}

export async function proveCavity(assetUrl: string, mixed = false) {
  const request: IconRenderRequest = {
    sources: [
      { id: "stock", assetUrl },
      mixed ? { id: "left", assetUrl, role: "cutter", transform: { position: [0.84, 0, 0], rotation: [0, 0, 0, 1], scale: [0.5, 0.5, 0.5] } } :
        { id: "left", assetUrl, role: "cutter", transform: { position: [-0.39, 0, 0.1], rotation: [0, 0, 0, 1], scale: [0.22, 0.22, 0.22] } },
      mixed ? { id: "right", assetUrl, role: "cutter", transform: { position: [-0.38, 0, 0.12], rotation: [0, 0, 0, 1], scale: [0.21, 0.21, 0.21] } } :
        { id: "right", assetUrl, role: "cutter", transform: { position: [0.38, 0.1, -0.16], rotation: [0, 0, 0, 1], scale: [0.27, 0.27, 0.27] } },
    ],
    width: 240, height: 240, format: "svg",
    camera: { projection: "orthographic", position: [0, 12, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 100 },
    drawing: { background: false, fill: false, visibleLines: false },
    section: { origin: [0, 0, 0], normal: [0, 1, 0], hatch: "solid" },
  };
  const rendered = await iconRenderPort.render(request);
  const cell = document.createElement("figure");
  cell.innerHTML = rendered.svgMarkup!;
  document.body.append(cell);
  const paths = cell.querySelector("#section-fills path")?.getAttribute("d");
  const parts = paths?.split("Z").filter(Boolean).map(loop =>
    [...loop.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map(point => [Number(point[1]), Number(point[2])])) ?? [];
  if (mixed) {
    const radical = (0.84 ** 2 + 1 - 0.5 ** 2) / (2 * 0.84);
    const overlap = Math.acos(radical) + 0.5 ** 2 * Math.acos((0.84 - radical) / 0.5) - 0.84 * Math.sqrt(1 - radical ** 2);
    const expected = (Math.PI - overlap - Math.PI * 0.21 ** 2) * 100 ** 2;
    const ringArea = (points: number[][]) => Math.abs(points.reduce((sum, [x, y], index) => {
      const [u, v] = points[(index + 1) % points.length]!;
      return sum + x! * v! - y! * u!;
    }, 0)) / 2;
    const [outer, inner] = parts.map(ringArea).sort((a, b) => b - a);
    return { loops: parts.length, matched: outer !== undefined && inner !== undefined && Math.abs(outer - inner - expected) < 80 };
  }
  const circles = [[0, 0, 100], [39, -10, 22], [-38, 16, 100 * Math.sqrt(0.27 ** 2 - 0.1 ** 2)]];
  const matched = circles.every(([x, y, radius]) =>
    parts.some(points => points.length >= 12 && points.every(([px, py]) => Math.abs(Math.hypot(px! - x!, py! - y!) - radius!) < 0.08)));
  return { loops: parts.length, matched };
}

export async function proveNativeAttachments(dual: string, sourceOnly: string) {
  const signal = new AbortController().signal;
  const response = await fetch(dual, { signal });
  if (!response.ok) throw new Error("Missing isolated native GLB");
  const original = new Uint8Array(await response.arrayBuffer());
  const file = await normalizedOriginalModelV1(new File([original], "tetrahedron.glb", { type: "model/gltf-binary" }), 8 * 1024 * 1024,
    { signal, progress: () => {} });
  const retained = new Uint8Array(await file.arrayBuffer());
  const normalized = URL.createObjectURL(file);
  try {
    const settings = {
      width: 240, height: 240, format: "svg",
      camera: { projection: "orthographic", position: [0.08, -0.1, 0.06], target: [0, 0, 0], up: [0, 0, 1], zoom: 6400 },
      drawing: { background: false, fill: false, hiddenLines: true },
    } satisfies Omit<IconRenderRequest, "sources" | "assetUrl">;
    const nativeSvg = (await iconRenderPort.render({ ...settings, assetUrl: normalized }, signal)).svgMarkup!;
    const meshSvg = (await iconRenderPort.render({ ...settings, assetUrl: sourceOnly }, signal)).svgMarkup!;
    return { exact: original.length === retained.length && original.every((value, index) => retained[index] === value),
      lineworkChanged: nativeSvg !== meshSvg };
  } finally {
    URL.revokeObjectURL(normalized);
  }
}
