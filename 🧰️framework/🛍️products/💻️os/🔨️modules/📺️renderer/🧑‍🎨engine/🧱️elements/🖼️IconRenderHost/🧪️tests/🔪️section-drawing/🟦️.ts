/** 🔪️ Section cuts of the React drawing on the shared fixture, checked with polygon clipping and the rasterized markup. */
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";
import polygonClipping from "polygon-clipping";
import sharp from "sharp";
import { describe, expect, test } from "bun:test";
import { BoxGeometry, CylinderGeometry, Group, Mesh, MeshStandardMaterial, Scene } from "three";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import { buildIconCamera } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx";
import { iconRasterPlan } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖼️raster/🟦️.ts";
import { drawIconSvg, ICON_SOURCE_LAYER } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";
import { decodePayload } from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🟦️.ts";
import cylinder from "../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json";
import { pixelSized } from "../🧫️fixtures/📐️pixel-sized/🟦️";

interface Box { layer: string; color: string; box: [[number, number, number], [number, number, number]] }
interface Case { name: string; camera: { position: [number, number, number]; target: [number, number, number]; up: [number, number, number] }; section: NonNullable<IconRenderRequest["section"]>; capArea: number; capLayers: string[]; sectionLength: number; hatchLength: number }

const fixture: { drawings: { width: number; height: number; zoom: number; room: Box[]; cases: Case[] } } = JSON.parse(readFileSync(new URL("../🧫️fixtures/🔪️section-cut/🔣️.json", import.meta.url), "utf8"));
const { width, height, zoom, room, cases } = fixture.drawings;
const DOMParser = new JSDOM("").window.DOMParser;

function scene(): Scene {
  const built = new Scene();
  for (const { layer, color, box: [low, high] } of room) {
    const mesh = new Mesh(new BoxGeometry(high[0] - low[0], high[1] - low[1], high[2] - low[2]), new MeshStandardMaterial({ color }));
    mesh.position.set((low[0] + high[0]) / 2, (low[1] + high[1]) / 2, (low[2] + high[2]) / 2);
    mesh.userData[ICON_SOURCE_LAYER] = layer;
    built.add(mesh);
  }
  return built;
}

function requestOf({ camera, section }: Case, extra: Partial<Extract<IconRenderRequest, { assetUrl: string }>> = {}): IconRenderRequest {
  return { assetUrl: "room.glb", format: "svg", width, height, background: "#ffffff", camera: { projection: "orthographic", zoom, ...camera }, lights: { ambientIntensity: 0.5, ambientColor: "#ffffff", sunAzimuth: 30, sunElevation: 45, sunIntensity: 0.8, sunColor: "#ffffff" }, drawing: { visibleLines: true, outlineLines: true, outlineWidth: 1.5 }, section, ...extra };
}

const draw = (example: Case, extra: Partial<Extract<IconRenderRequest, { assetUrl: string }>> = {}) => drawIconSvg(scene(), buildIconCamera(requestOf(example, extra)), requestOf(example, extra), { stroke: "#111111" });
const parse = (markup: string) => new DOMParser().parseFromString(markup, "image/svg+xml").documentElement;
const points = (data: string) => [...data.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((match): [number, number] => [Number(match[1]), Number(match[2])]);
const paths = (root: Element, id: string) => [...root.querySelectorAll(`#${id} path`)];
const lineLength = (data: string) => data.split("M").filter(Boolean).reduce((sum, chain) => {
  const list = points(chain);
  if (chain.endsWith("Z")) list.push(list[0]!);
  return sum + list.slice(1).reduce((total, point, index) => total + Math.hypot(point[0] - list[index]![0], point[1] - list[index]![1]), 0);
}, 0);

function evenOddArea(data: string): number {
  const [first, ...rest] = data.split("Z").filter(Boolean).map((loop) => [points(loop)]);
  const shoelace = (ring: [number, number][]) => Math.abs(ring.slice(1).reduce((sum, p, index) => sum + ring[index]![0] * p[1] - p[0] * ring[index]![1], 0)) / 2;
  return polygonClipping.xor(first!, ...rest).reduce((sum, polygon) => sum + shoelace(polygon[0]!) - polygon.slice(1).reduce((holes, hole) => holes + shoelace(hole), 0), 0);
}

describe("section drawings", () => {
  for (const example of cases) {
    test(example.name, async () => {
      const markup = await draw(example);
      const root = parse(markup);
      expect(await draw(example)).toBe(markup);
      const caps = paths(root, "section-fills");
      expect([...new Set(caps.map((path) => path.parentElement!.getAttribute("data-layer")!))].sort()).toEqual([...example.capLayers].sort());
      expect(caps.reduce((sum, path) => sum + evenOddArea(path.getAttribute("d")!), 0)).toBeCloseTo(example.capArea, 0);
      const outline = paths(root, "section-lines").reduce((sum, path) => sum + lineLength(path.getAttribute("d")!), 0);
      expect(Math.abs(outline - example.sectionLength)).toBeLessThan(2);
      expect(root.querySelector("#section-lines")!.getAttribute("stroke-width")).toBe("3");
      expect([...root.querySelectorAll(":scope > g")].at(-1)!.id).toBe("section-lines");
      const hatch = paths(root, "section-hatch").reduce((sum, path) => sum + lineLength(path.getAttribute("d")!), 0);
      expect(Math.abs(hatch - example.hatchLength)).toBeLessThanOrEqual(0.03 * example.hatchLength);
      if (example.capLayers.length && example.section.hatch === "solid") {
        const { data, info } = await sharp(Buffer.from(pixelSized(markup))).flatten({ background: "#ffffff" }).removeAlpha().raw().toBuffer({ resolveWithObject: true });
        const inks = new Set(caps.map((path) => path.getAttribute("fill")));
        const painted = Array.from({ length: info.width * info.height }, (_, index) => `#${[0, 1, 2].map((channel) => data[index * 3 + channel]!.toString(16).padStart(2, "0")).join("")}`).filter((color) => inks.has(color)).length;
        expect(painted).toBeGreaterThan(example.capArea * 0.55);
      }
    });
  }

  test("the floor inside the cut walls is filled up to them and does not leak onto the sheet", async () => {
    for (const example of cases.slice(0, 3)) {
      const floor = paths(parse(await draw(example)), "fills").filter((path) => path.getAttribute("data-role") !== "backing");
      const area = floor.reduce((sum, path) => sum + evenOddArea(path.getAttribute("d")!), 0);
      expect(area).toBeGreaterThanOrEqual(5.4 * 3.4 * zoom ** 2 - 1);
      expect(area).toBeLessThanOrEqual(6 * 4 * zoom ** 2 + 1);
    }
  });

  test("nothing of the removed half is drawn", async () => {
    const root = parse(await draw(cases[0]!));
    expect(root.querySelector('[data-layer="roof"]')).toBeNull();
    expect(paths(root, "fills").map((path) => path.getAttribute("fill"))).not.toContain("#c03030");
  });

  test("a hidden layer is neither cut nor drawn, and a given fill colours the ink", async () => {
    const root = parse(await draw(cases[0]!, { drawing: { layerMappings: [{ source: "walls", visible: false }] } }));
    expect(paths(root, "section-fills")).toHaveLength(0);
    expect(paths(root, "section-lines")).toHaveLength(0);
    const filled = parse(await draw(cases[1]!));
    expect(paths(filled, "section-hatch").map((path) => path.getAttribute("stroke"))).toEqual(["#204080"]);
    expect(new Set(paths(filled, "section-fills").map((path) => path.getAttribute("fill")))).toEqual(new Set(["#ffffff"]));
  });

  test("layer face opacity multiplies cut opacity and selects vector raster surfaces", async () => {
    const drawing = { layerMappings: [{ source: "walls", opacity: 0.375 }] };
    const root = parse(await draw(cases[0]!, { drawing }));
    const caps = paths(root, "section-fills").filter((path) => path.parentElement!.getAttribute("data-layer") === "walls");
    expect(caps.length).toBeGreaterThan(0);
    expect(caps.map((path) => Number(path.getAttribute("fill-opacity") ?? 1))).toEqual(caps.map(() => 0.375));
    expect(iconRasterPlan(requestOf(cases[0]!, { drawing })).surfaces).toBe(false);
    expect(paths(root, "section-lines").length).toBeGreaterThan(0);
  });

  test("a line drawing keeps its cut faces open unless they are solid", async () => {
    const lines = { fill: false };
    expect(paths(parse(await draw(cases[1]!, { drawing: lines })), "section-fills")).toHaveLength(0);
    expect(paths(parse(await draw(cases[0]!, { drawing: lines })), "section-fills").length).toBeGreaterThan(0);
  });

  test("section width and raster sections follow the request", async () => {
    const root = parse(await draw(cases[0]!, { drawing: { sectionWidth: 5 }, resolution: 192 }));
    expect(root.querySelector("#section-lines")!.getAttribute("stroke-width")).toBe("10");
    expect(iconRasterPlan(requestOf(cases[0]!)).sections).toEqual(["section-fills", "section-hatch", "section-lines", "hidden-lines", "visible-lines", "outline-lines"]);
    expect(iconRasterPlan(requestOf(cases[0]!, { section: undefined })).sections).toEqual(["hidden-lines", "visible-lines", "outline-lines"]);
  });

  test("authored cylinder refines a coarse mesh section toward the analytic disk", async () => {
    const geometry = new CylinderGeometry(1, 1, 2, 6).rotateX(Math.PI / 2).translate(0, 0, 1);
    const material = new MeshStandardMaterial({ color: "#808080" });
    const source = new Group();
    source.position.set(0.3, -0.2, 0);
    source.add(new Mesh(geometry, material));
    const built = new Scene();
    built.add(source);
    const request = requestOf(cases[0]!);
    const camera = buildIconCamera(request);
    const payload = decodePayload(new TextEncoder().encode(JSON.stringify(cylinder)));
    expect(payload.cylinder).toBeDefined();
    const drawArea = async (analytic: boolean) => {
      const breps = analytic ? [{ source, payload, matrixWorld: () => source.matrixWorld.elements }] : undefined;
      const markup = await drawIconSvg(built, camera, request, { stroke: "#111111", breps });
      return paths(parse(markup), "section-fills").reduce((sum, path) => sum + evenOddArea(path.getAttribute("d")!), 0);
    };
    try {
      const fallback = await drawArea(false), refined = await drawArea(true);
      const disk = Math.PI * zoom ** 2;
      expect(Math.abs(fallback - disk)).toBeGreaterThan(500);
      expect(Math.abs(refined - disk)).toBeLessThan(80);
      expect(Math.abs(refined - disk)).toBeLessThan(Math.abs(fallback - disk));
    } finally {
      geometry.dispose();
      material.dispose();
    }
  });

  test("cancels within one slice", async () => {
    const controller = new AbortController();
    controller.abort();
    await expect(drawIconSvg(scene(), buildIconCamera(requestOf(cases[0]!)), requestOf(cases[0]!), { stroke: null, signal: controller.signal })).rejects.toThrow();
  });
});
