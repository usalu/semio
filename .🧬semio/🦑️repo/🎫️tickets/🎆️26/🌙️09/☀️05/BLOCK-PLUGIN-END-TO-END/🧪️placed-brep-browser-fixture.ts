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
