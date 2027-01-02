// @vitest-environment node
/** 📐️ DXF drawings, read back and audited by ezdxf. */
import { describe, expect, it } from "vitest";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import fixture from "../🧫️fixtures/📐️dxf/🔣️.json";
import contourFixture from "../../📤️export/📐️dxf/🧪️tests/🔣️.json";
import lineweights from "../../📤️export/📐️dxf/🧪️tests/lineweights.json";
import * as THREE from "three";
import { iconRenderCameraPose } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx";
import { drawIconSvg } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";
import { writeIconDxf } from "../../📤️export/📐️dxf/🟦️.ts";
import { writeSvg } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/📤️svg/🟦️.ts";

const ORACLE = fileURLToPath(new URL("./🐍️.py", import.meta.url));

function read(drawings: readonly Uint8Array[]) {
  const folder = mkdtempSync(join(tmpdir(), "semio-dxf-"));
  try {
    const files = drawings.map((bytes, index) => {
      const file = join(folder, `${index}.dxf`);
      writeFileSync(file, bytes);
      return file;
    });
    return JSON.parse(execFileSync("uv", ["run", "--script", ORACLE, ...files], { encoding: "utf8" })) as { audit: string[]; linetypes: Record<string, number[]>; layers: Record<string, unknown>; entities: { type: string; layer: string }[] }[];
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

describe("Icon DXF export", () => {
  it("draws every fixture as CAD entities that pass the audit", () => {
    const summaries = read(fixture.drawings.map((sample) => writeIconDxf(sample.svg)));
    for (const [index, sample] of fixture.drawings.entries()) expect(summaries[index], sample.name).toEqual(sample.expected);
  }, 120_000);

  it("rounds custom widths to valid CAD lineweights while retaining editable centerlines", () => {
    const drawings = lineweights.cases.map(({ width }) => writeIconDxf(`<svg width="10mm" height="10mm" viewBox="0 0 10 10"><path d="M1,2L9,8" fill="none" stroke="black" stroke-width="${width}"/></svg>`));
    for (const [index, drawing] of read(drawings).entries()) {
      expect(drawing.audit).toEqual([]);
      expect(drawing.entities).toMatchObject([{ type: "LWPOLYLINE", lineweight: lineweights.cases[index]!.lineweight, points: [[1, 8], [9, 2]] }]);
    }
  }, 120_000);

  it("preserves calibrated orthographic scale in paper millimetres at both densities", async () => {
    const [modelWidth, modelHeight] = fixture.calibrated.modelMetres;
    const scene = new THREE.Scene();
    scene.add(new THREE.Mesh(new THREE.BoxGeometry(modelWidth, 0.2, modelHeight), new THREE.MeshStandardMaterial()));
    const outputs: Uint8Array[] = [];
    for (const sample of fixture.calibrated.cases) {
      const request = {
        assetUrl: "calibration.glb", format: "svg" as const, width: sample.width, height: sample.height,
        resolution: sample.dpi, scale: sample.scale,
        camera: { position: [0, -10, 0] as [number, number, number], target: [0, 0, 0] as [number, number, number], up: [0, 0, 1] as [number, number, number], zoom: 20, projection: "orthographic" as const },
        lights: { sunAzimuth: 45, sunElevation: 35, sunIntensity: 1, ambientIntensity: 1, sunColor: "#ffffff", ambientColor: "#ffffff" },
        drawing: { background: false, fill: false, visibleLines: true },
      };
      const pose = iconRenderCameraPose(request, scene);
      const camera = new THREE.OrthographicCamera(-sample.width / 2, sample.width / 2, sample.height / 2, -sample.height / 2, 0.1, 100);
      camera.position.fromArray(pose.position); camera.up.fromArray(pose.up ?? request.camera.up); camera.lookAt(...pose.target); camera.zoom = pose.zoom; camera.updateProjectionMatrix();
      outputs.push(writeIconDxf(await drawIconSvg(scene, camera, request, { stroke: "#000000" })));
    }
    const drawings = read(outputs);
    for (const [index, sample] of fixture.calibrated.cases.entries()) {
      const drawing = drawings[index]!;
      expect(drawing.audit).toEqual([]);
      const points = drawing.entities.flatMap((entity) => (entity as { points?: number[][] }).points ?? []);
      expect(points.length).toBeGreaterThan(0);
      const extent = [0, 1].map((axis) => Math.max(...points.map((point) => point[axis]!)) - Math.min(...points.map((point) => point[axis]!)));
      expect(extent[0]).toBeCloseTo(sample.expectedMm[0]!, 1);
      expect(extent[1]).toBeCloseTo(sample.expectedMm[1]!, 1);
    }
  }, 120_000);

  it("retains nested stroke opacity while clipping to the sheet", () => {
    const svg = '<svg width="10mm" height="10mm" viewBox="0 0 10 10"><g opacity="0.5" fill="none"><path d="M-5,5L15,5" stroke="#ff0000" stroke-opacity="0.5"/></g></svg>';
    const [drawing] = read([writeIconDxf(svg)]);
    expect(drawing!.audit).toEqual([]);
    expect(drawing!.entities).toMatchObject([{ type: "LWPOLYLINE", color: "#ff0000", opacity: 0.25, points: [[0, 5], [10, 5]] }]);
  }, 120_000);

  it("retains independently translucent CAD entities when group compositing may differ", () => {
    const sample = contourFixture.groupOpacity[0]!;
    const svg = `<svg width="10mm" height="10mm" viewBox="0 0 10 10">${sample.content}</svg>`;
    let warnings = 0;
    const [drawing] = read([writeIconDxf(svg, () => warnings++)]);
    expect(warnings).toBe(1);
    expect(drawing!.audit).toEqual([]);
    expect(drawing!.entities).toMatchObject([{ type: "HATCH", opacity: 0.5 }, { type: "HATCH", opacity: 0.5 }]);
  }, 120_000);

  it("keeps oversized ellipse hatch clipping within physical tolerance", () => {
    const folder = mkdtempSync(join(tmpdir(), "semio-dxf-clip-"));
    try {
      const file = join(folder, "clip.dxf");
      writeFileSync(file, writeIconDxf(contourFixture.largeClip.markup));
      const result = JSON.parse(execFileSync("uv", ["run", "--script", ORACLE, "--clip-error", file], { encoding: "utf8" }));
      expect(result.audit).toBe(0);
      expect(result.error).toBeLessThanOrEqual(contourFixture.largeClip.toleranceMm);
    } finally { rmSync(folder, { recursive: true, force: true }); }
  }, 120_000);

  it("scales authored dash patterns to millimetres", () => {
    const svg = '<svg width="10mm" height="10mm" viewBox="0 0 20 20"><path d="M0,10L20,10" fill="none" stroke="#ff0000" stroke-dasharray="6 2"/></svg>';
    const [drawing] = read([writeIconDxf(svg)]);
    expect(drawing!.audit).toEqual([]);
    expect(drawing!.linetypes).toEqual({ DASHED: [3, -1] });
  }, 120_000);

  it("continues dash patterns through open and closed contour vertices", () => {
    const folder = mkdtempSync(join(tmpdir(), "semio-dxf-dash-"));
    try {
      const file = join(folder, "dash.dxf");
      writeFileSync(file, writeIconDxf(contourFixture.dashContinuity.markup));
      const result = JSON.parse(execFileSync("uv", ["run", "--script", ORACLE, "--polyline-flags", file], { encoding: "utf8" }));
      expect(result.audit).toBe(0);
      expect(result.flags).toEqual(contourFixture.dashContinuity.flags);
    } finally { rmSync(folder, { recursive: true, force: true }); }
  }, 120_000);

  it("retains touching subpaths as separate editable CAD contours", () => {
    const [drawing] = read([writeIconDxf(contourFixture.touchingSubpaths.markup)]);
    expect(drawing!.audit).toEqual([]);
    expect(drawing!.entities).toMatchObject(contourFixture.touchingSubpaths.points.map(points => ({ type: "LWPOLYLINE", points })));
  }, 120_000);

  it("keeps disjoint filled loops as separate outer boundaries", () => {
    const svg = '<svg width="10mm" height="10mm" viewBox="0 0 10 10"><path d="M1,1L3,1L3,3L1,3ZM7,7L9,7L9,9L7,9Z" fill="#ff0000"/></svg>';
    const [drawing] = read([writeIconDxf(svg)]);
    expect(drawing!.audit).toEqual([]);
    expect(drawing!.entities).toMatchObject([{ type: "HATCH", loops: [{ hole: false }, { hole: false }] }]);
  }, 120_000);

  it("keeps distinct source layers distinct in CAD", () => {
    const sample = fixture.layerIdentity;
    const sources = [...sample.sources, ...sample.longSuffixes.map(suffix => sample.longPrefix.repeat(sample.longRepeat) + suffix)];
    const group = (source: string, index: number) => `<g data-layer="${source}"><path d="M0,${index}L10,${index}"/></g>`;
    const svg = (items: string[]) => `<svg width="10mm" height="10mm" viewBox="0 0 10 10"><g id="visible-lines" fill="none" stroke="black">${items.map(group).join("")}</g></svg>`;
    const [drawing, reversed] = read([writeIconDxf(svg(sources)), writeIconDxf(svg([...sources].reverse()))]);
    expect(drawing!.audit).toEqual([]);
    expect(reversed!.audit).toEqual([]);
    const names = drawing!.entities.map(entity => entity.layer);
    expect(names[0]).toBe(names[4]);
    expect(new Set(names.map(name => name.toLowerCase())).size).toBe(sources.length - 1);
    expect(names[2]).toBe("VISIBLE-Walls_A");
    expect(names.every(name => name.length <= 255)).toBe(true);
    expect(reversed!.entities.map(entity => entity.layer).reverse()).toEqual(names);
  }, 120_000);

  it("decodes layer metadata exactly once before naming CAD layers", () => {
    const groups = fixture.layerEntities.map((source, index) => `<g data-layer="${source}"><path d="M0,${index}L10,${index}"/></g>`).join("");
    const svg = `<svg width="10mm" height="10mm" viewBox="0 0 10 10"><g id="visible-lines" fill="none" stroke="black">${groups}</g></svg>`;
    const [drawing] = read([writeIconDxf(svg)]);
    expect(drawing!.audit).toEqual([]);
    expect(drawing!.entities.map(entity => entity.layer)).toEqual([
      "VISIBLE-Walls&lt_", "VISIBLE-Walls_", "VISIBLE-Line_Break", "VISIBLE-Line_Break",
      "VISIBLE-Line&#xA_Break", "VISIBLE-Quote's", "VISIBLE-Tabs_and_returns",
    ]);
  }, 120_000);

  it("is deterministic", () => {
    const build = () => Buffer.from(writeIconDxf(fixture.drawings[1]!.svg));
    expect(build().equals(build())).toBe(true);
  });

  it.each(fixture.rejected)("refuses markup it would draw wrongly: %s", (markup) => {
    expect(() => writeIconDxf(markup)).toThrow();
  });

  it("layers every section the drawing writer emits by line class and source layer", async () => {
    const paint = { color: "#336699", opacity: 0.5 };
    const loop = [[[-10, -10], [10, -10], [10, 10]] as [number, number][]];
    const chain = [{ points: [[-10, 0], [0, 5], [10, 0]] as [number, number][], closed: false }];
    const svg = await writeSvg(
      {
        width: 200,
        height: 100,
        millimetres: [200, 100],
        targets: [{ name: "Walls", color: "#000000", width: 1 }],
        grouped: true,
        background: paint,
        fills: [{ target: 0, paint, depth: 0, loops: loop }],
        fillOpacity: 0.5,
        caps: [{ target: 0, paint, loops: loop }],
        hatches: [{ target: 0, paint, loops: [[[-5, -5], [5, 5]]] }],
        hatchWidth: 0.25,
        lines: (["hidden-lines", "visible-lines", "outline-lines", "section-lines"] as const).map((section) => ({ section, style: { color: "#000000", width: 1, dashed: section === "hidden-lines" }, chains: [chain] })),
        easing: 2,
      },
      { due: () => false, pause: async () => {} } as Parameters<typeof writeSvg>[1],
    );
    const [drawing] = read([writeIconDxf(svg)]);
    expect(drawing!.audit).toEqual([]);
    expect(Object.keys(drawing!.layers).sort()).toEqual(["BACKGROUND", "CUT-Walls", "FILL-Walls", "HIDDEN-Walls", "OUTLINE-Walls", "VISIBLE-Walls"]);
    expect(drawing!.entities.map((entity) => entity.type).filter((type) => type === "HATCH")).toHaveLength(3);
    expect(drawing!.entities).toHaveLength(8);
  }, 120_000);
});
