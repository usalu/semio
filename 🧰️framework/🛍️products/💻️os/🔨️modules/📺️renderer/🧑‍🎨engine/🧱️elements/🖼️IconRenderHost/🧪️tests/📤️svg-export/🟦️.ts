/** 📐️ Three projections, colour arithmetic and SVGRenderer geometry with Sharp pixels as oracle for the first-party Icon SVG export. */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import sharp from "sharp";
import { AmbientLight, BoxGeometry, BufferGeometry, Color, DirectionalLight, EdgesGeometry, Float32BufferAttribute, LineBasicMaterial, LineSegments, Mesh, MeshStandardMaterial, PerspectiveCamera, QuadraticBezierCurve, Scene, Vector2, Vector3 } from "three";
import { SVGRenderer } from "three/examples/jsm/renderers/SVGRenderer.js";
import { Document, NodeIO } from "@gltf-transform/core";
import { clipIconSvgMarkupToEllipse, iconRenderPort } from "@semio-tech/ui-react";
import { describe, expect, it, vi } from "vitest";
import { drawIconSvg } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import { pixelSized } from "../🧫️fixtures/📐️pixel-sized/🟦️";

const host = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path: string) => JSON.parse(readFileSync(resolve(host, path), "utf8"));
const fixture = read("🧪️tests/🧫️fixtures/📤️svg-export/🔣️.json");

function fixtureCamera(): PerspectiveCamera {
  const camera = new PerspectiveCamera(fixture.camera.fov, fixture.width / fixture.height, 0.1, 10_000);
  camera.up.fromArray(fixture.camera.up);
  camera.position.fromArray(fixture.camera.position);
  camera.lookAt(new Vector3().fromArray(fixture.camera.target));
  camera.updateMatrixWorld();
  return camera;
}

it("reuses a decoded GLB for repeated icon previews", async () => {
  const model = new Document();
  const buffer = model.createBuffer();
  const positions = model.createAccessor().setType("VEC3").setArray(new Float32Array(fixture.geometry.positions.flat())).setBuffer(buffer);
  const indices = model.createAccessor().setType("SCALAR").setArray(new Uint16Array(fixture.geometry.indices)).setBuffer(buffer);
  const primitive = model.createPrimitive().setAttribute("POSITION", positions).setIndices(indices);
  model.createScene().addChild(model.createNode().setMesh(model.createMesh().addPrimitive(primitive)));
  const glb = await new NodeIO().writeBinary(model);
  const payload = await new Response(new Uint8Array(glb)).arrayBuffer();
  expect([...new Uint8Array(payload).subarray(0, 4)]).toEqual([0x67, 0x6c, 0x54, 0x46]);
  expect((await new NodeIO().readBinary(new Uint8Array(payload))).getRoot().listScenes()).toHaveLength(1);
  expect(payload.byteLength).toBe(glb.byteLength);
  const transport = vi.fn(async () => new Response(new Uint8Array(glb)));
  const request: IconRenderRequest = {
    format: "svg",
    assetUrl: "https://semio.test/preview-budget-fixture.glb",
    width: fixture.width,
    height: fixture.height,
    camera: {
      ...fixture.camera,
      position: [0, -fixture.camera.position[2], 0],
      up: [0, 0, 1],
      zoom: 1,
      projection: "perspective",
    },
    drawing: { fill: true, visibleLines: true },
  };
  vi.stubGlobal("fetch", transport);
  try {
    const first = await iconRenderPort.render(request);
    const second = await iconRenderPort.render(request);
    expect(first.svgMarkup).toMatch(/<path\b/);
    expect(second.svgMarkup).toEqual(first.svgMarkup);
    expect(transport).toHaveBeenCalledTimes(1);
  } finally {
    vi.unstubAllGlobals();
  }
});

it("draws meshes supplied by a separate Three.js instance", async () => {
  const other = createRequire(import.meta.url)("three") as typeof import("three");
  const geometry = new other.BufferGeometry();
  geometry.setAttribute("position", new other.Float32BufferAttribute(fixture.geometry.positions.flat(), 3));
  geometry.setIndex(fixture.geometry.indices);
  geometry.setAttribute("uv", new other.Float32BufferAttribute([0, 0, 1, 0, 0, 1], 2));
  const map = new other.DataTexture(new Uint8Array([255, 0, 0, 255]), 1, 1);
  const externalMesh = new other.Mesh(geometry, new other.MeshBasicMaterial({ map }));
  expect(externalMesh).not.toBeInstanceOf(Mesh);
  const scene = new Scene().add(externalMesh);
  const markup = await drawIconSvg(scene, fixtureCamera(), {
    format: "svg",
    assetUrl: "cross-package-fixture",
    width: fixture.width,
    height: fixture.height,
    camera: { ...fixture.camera, zoom: 1 },
    drawing: { fill: true },
  }, { stroke: fixture.material.stroke });
  expect(markup).toMatch(/<path\b/);
  expect(markup).toContain("#ff0000");
});

const emissiveIntensity = 9;

/** 💡️ The lit facet colour by three.js colour arithmetic in linear light: the face looks straight into the sun. */
function lit(): Color {
  const { lighting, material } = fixture;
  const light = new Color(lighting.ambientColor).multiplyScalar(lighting.ambientIntensity).add(new Color(lighting.sunColor).multiplyScalar(lighting.sunIntensity));
  return new Color(material.color).multiply(light).add(new Color(material.emissive).multiplyScalar(emissiveIntensity));
}

const lights = { ...fixture.lighting, sunAzimuth: 0, sunElevation: 90 };

function renderFixture(): string {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(fixture.geometry.positions.flat(), 3));
  geometry.setAttribute("normal", new Float32BufferAttribute(fixture.geometry.normals.flat(), 3));
  geometry.setIndex(fixture.geometry.indices);
  const material = new MeshStandardMaterial({
    color: fixture.material.color,
    emissive: fixture.material.emissive,
    metalness: fixture.material.metalness,
    roughness: fixture.material.roughness,
  });
  const mesh = new Mesh(geometry, material);
  const outline = new LineSegments(new EdgesGeometry(geometry), new LineBasicMaterial({ color: fixture.material.stroke }));
  outline.scale.setScalar(1.001);
  mesh.add(outline);
  const scene = new Scene();
  scene.background = new Color(fixture.background);
  scene.add(mesh, new AmbientLight(fixture.lighting.ambientColor, fixture.lighting.ambientIntensity));
  const sun = new DirectionalLight(fixture.lighting.sunColor, fixture.lighting.sunIntensity);
  sun.position.copy(new Vector3(...fixture.lighting.sunDirection));
  scene.add(sun);
  const camera = fixtureCamera();
  const renderer = new SVGRenderer();
  renderer.overdraw = 0;
  renderer.setSize(fixture.width, fixture.height);
  renderer.render(scene, camera);
  const element = renderer.domElement;
  const backdrop = element.ownerDocument.createElementNS("http://www.w3.org/2000/svg", "rect");
  for (const [name, value] of Object.entries({ x: -fixture.width / 2, y: -fixture.height / 2, width: fixture.width, height: fixture.height, fill: new Color(fixture.background).getStyle() })) backdrop.setAttribute(name, String(value));
  element.removeAttribute("style");
  element.prepend(backdrop);
  const face = [...element.querySelectorAll("path")].find((path) => path.getAttribute("style")?.includes("fill:rgb("))!;
  face.setAttribute("style", `fill:${lit().getStyle()}`);
  const markup = new XMLSerializer().serializeToString(element);
  return fixture.shape === "ellipse" ? clipIconSvgMarkupToEllipse(markup, fixture.width, fixture.height) : markup;
}

describe("📐️ Icon SVG export", () => {
  

  it("draws the triangle Three projects, lit in linear light, with its profile, ellipse and Sharp pixels", async () => {
    const material = new MeshStandardMaterial({ color: fixture.material.color, emissive: fixture.material.emissive, emissiveIntensity, metalness: fixture.material.metalness, roughness: fixture.material.roughness });
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new Float32BufferAttribute(fixture.geometry.positions.flat(), 3));
    geometry.setIndex(fixture.geometry.indices);
    const scene = new Scene();
    scene.add(new Mesh(geometry, material));
    const request: IconRenderRequest = {
      assetUrl: "fixture.glb", camera: { ...fixture.camera, projection: "perspective", zoom: 1 }, lights,
      width: fixture.width, height: fixture.height, format: "svg", background: fixture.background,
    };
    const markup = clipIconSvgMarkupToEllipse(await drawIconSvg(scene, fixtureCamera(), request, { stroke: fixture.material.stroke }), fixture.width, fixture.height);
    const document = new DOMParser().parseFromString(markup, "image/svg+xml");
    const paths = [...document.querySelectorAll("path")];
    expect(paths).toHaveLength(fixture.expected.pathCount);
    expect(new Color(paths[0]!.getAttribute("fill")!).getStyle()).toBe(fixture.expected.fill);
    expect(lit().getStyle()).toBe(fixture.expected.fill);
    expect(new Color(paths[1]!.parentElement!.getAttribute("stroke")!).getStyle()).toBe(fixture.expected.stroke);
    const points = (element: Element) => [...element.getAttribute("d")!.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((match) => [Number(match[1]), Number(match[2])]);
    const reference = new DOMParser().parseFromString(renderFixture(), "image/svg+xml").querySelector('path[style^="fill:rgb"]')!;
    for (const corner of points(reference)) expect(points(paths[0]!).some((point) => Math.hypot(point[0]! - corner[0]!, point[1]! - corner[1]!) < 0.01), corner.join()).toBe(true);
    expect(document.querySelector('clipPath[id="semio-icon-ellipse-clip"] ellipse')).not.toBeNull();
    const image = await sharp(Buffer.from(pixelSized(markup))).ensureAlpha().raw().toBuffer();
    for (const probe of fixture.expected.probes) {
      const offset = (probe.position[1] * fixture.width + probe.position[0]) * 4;
      expect([...image.subarray(offset, offset + 4)], probe.position.join(",")).toEqual(probe.rgba);
    }
    geometry.dispose();
    material.dispose();
  });
});

describe("📚️ SVG drawing layers", () => {
  it("matches the drawing fixture with Three.js projections and Sharp compositing", async () => {
    const camera = fixtureCamera();
    const points = fixture.geometry.positions.map((position: [number, number, number]) => {
      const projected = new Vector3(...position).project(camera);
      return new Vector2(projected.x * fixture.width / 2, -projected.y * fixture.height / 2);
    });
    const emit = (command: string, point: Vector2) => `${command}${point.x},${point.y}`;
    for (const sample of fixture.drawingCases) {
      const drawing = sample.drawing;
      const radius = drawing.lineEasing ?? 0;
      const cornerCurves = points.map((point: Vector2, index: number) => {
        const previous: Vector2 = points[(index + 2) % 3];
        const next: Vector2 = points[(index + 1) % 3];
        const trim = Math.min(radius, previous.distanceTo(point) / 2, next.distanceTo(point) / 2);
        return new QuadraticBezierCurve(
          point.clone().lerp(previous, trim / previous.distanceTo(point)),
          point,
          point.clone().lerp(next, trim / next.distanceTo(point)),
        );
      });
      const paths = points.map((point: Vector2, index: number) => {
        const next = (index + 1) % 3;
        if (!radius) return (index === 0 ? emit("M", point) : "") + emit("L", points[next]);
        const from = cornerCurves[index];
        const to = cornerCurves[next];
        return (index === 0 ? emit("M", from.v2) : "") + emit("L", to.v0) + emit("Q", to.v1) + emit(" ", to.v2);
      });
      const document = new DOMParser().parseFromString(renderFixture(), "image/svg+xml");
      const svg = document.documentElement;
      const clip = svg.querySelector("g")!;
      const rect = clip.querySelector("rect")!;
      const fill = [...clip.querySelectorAll("path")].find((path) => path.getAttribute("style")?.includes("fill:rgb("))!;
      const line = document.createElementNS(svg.namespaceURI, "path");
      const stroke = new Color(drawing.outlineLines ? drawing.outlineColor : drawing.visibleColor ?? fixture.material.stroke).getStyle();
      line.setAttribute("d", paths.join("") + "Z");
      line.setAttribute("style", `fill:none;stroke:${stroke};stroke-width:${drawing.outlineLines ? drawing.outlineWidth : drawing.visibleWidth ?? 1};stroke-linecap:round`);
      clip.replaceChildren();
      const group = (id: string, child: Element) => {
        const layer = document.createElementNS(svg.namespaceURI, "g");
        layer.setAttribute("id", id);
        if (id === "fills" && drawing.fillOpacity !== undefined) layer.setAttribute("opacity", String(drawing.fillOpacity));
        layer.append(child);
        clip.append(layer);
      };
      if (sample.backgroundOpacity) rect.setAttribute("fill-opacity", sample.backgroundOpacity);
      if (drawing.background !== false) group("background", rect);
      if (drawing.fillColor) fill.setAttribute("style", `fill:${new Color(drawing.fillColor).getStyle()}`);
      if (drawing.fill !== false) group("fills", fill);
      if (drawing.outlineLines) group("outline-lines", line);
      else if (drawing.visibleLines !== false) group("visible-lines", line);
      expect([...clip.children].map((layer) => layer.id), sample.name).toEqual(sample.groups);
      if (sample.stroke) {
        expect(stroke).toBe(sample.stroke);
        expect((line.getAttribute("d")?.match(/M/g) ?? []).length).toBe(sample.moveCount);
        expect((line.getAttribute("d")?.match(/Q/g) ?? []).length).toBe(sample.roundedCount);
      }
      const markup = new XMLSerializer().serializeToString(svg);
      const image = await sharp(Buffer.from(markup)).ensureAlpha().raw().toBuffer();
      const offset = (32 * fixture.width + 48) * 4;
      const expected = sample.center ?? (drawing.fill !== false ? fixture.expected.probes[0].rgba : drawing.background !== false ? fixture.expected.probes[1].rgba : [0, 0, 0, 0]);
      const actual = [...image.subarray(offset, offset + 4)];
      if (sample.center) actual.forEach((channel, axis) => expect(Math.abs(channel - expected[axis]), sample.name).toBeLessThanOrEqual(1));
      else expect(actual, sample.name).toEqual(expected);
    }
  });
});

describe("🖋️ React layered SVG output", () => {
  it("sends the same visible styles and layer controls as the reference", async () => {
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new Float32BufferAttribute(fixture.geometry.positions.flat(), 3));
    geometry.setIndex(fixture.geometry.indices);
    const scene = new Scene();
    const material = new MeshStandardMaterial({ color: fixture.material.color, emissive: fixture.material.emissive, emissiveIntensity });
    scene.add(new Mesh(geometry, material));
    const camera = fixtureCamera();
    try {
      for (const sample of fixture.drawingCases) {
        const request: IconRenderRequest = {
          assetUrl: "fixture.glb", camera: { ...fixture.camera, projection: "perspective", zoom: 1 }, lights,
          width: fixture.width, height: fixture.height, format: "svg", background: sample.background ?? fixture.background, drawing: sample.drawing,
        };
        const markup = await drawIconSvg(scene, camera, request, { stroke: fixture.material.stroke });
        const svg = new DOMParser().parseFromString(markup, "image/svg+xml").documentElement;
        expect([...svg.children].map((layer) => layer.id), sample.name).toEqual(sample.groups);
        if (sample.backgroundOpacity) {
          const pixels = await sharp(Buffer.from(pixelSized(markup))).ensureAlpha().raw().toBuffer();
          const offset = (32 * fixture.width + 48) * 4;
          pixels.subarray(offset, offset + 4).forEach((channel, axis) => expect(Math.abs(channel - sample.center[axis]), sample.name).toBeLessThanOrEqual(1));
        }
        const lines = svg.querySelector(sample.drawing.outlineLines ? "#outline-lines" : "#visible-lines");
        if (sample.stroke) {
          expect(new Color(lines?.getAttribute("stroke") ?? "").getStyle()).toBe(sample.stroke);
          expect(Number(lines?.getAttribute("stroke-width"))).toBe(sample.drawing.outlineLines ? sample.drawing.outlineWidth : sample.drawing.visibleWidth ?? 1);
          const path = [...(lines?.querySelectorAll("path") ?? [])].map((path) => path.getAttribute("d")).join("");
          expect((path.match(/M/g) ?? []).length, sample.name).toBe(sample.moveCount);
          expect((path.match(/Q/g) ?? []).length, sample.name).toBe(sample.roundedCount);
        }
        if (sample.fill) {
          const fill = svg.querySelector("#fills");
          expect(Number(fill?.getAttribute("opacity"))).toBe(sample.drawing.fillOpacity);
          expect(new Color(fill?.querySelector("path")?.getAttribute("fill") ?? "").getStyle()).toBe(sample.fill);
        }
      }
    } finally {
      geometry.dispose();
      material.dispose();
    }
  });
});

it("preserves preview aspect ratio and straight alpha within the upload budget with Sharp", async () => {
  const raster = fixture.previewRaster;
  for (const sample of raster.cases) {
    const [width, height] = sample.sourceSize;
    const bound = Math.max(...sample.expectedSize);
    const markup = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><rect width="${width}" height="${height}" fill="${raster.fill}" fill-opacity="${raster.opacity}"/></svg>`;
    const { data, info } = await sharp(Buffer.from(markup)).resize({ width: bound, height: bound, fit: "inside", withoutEnlargement: !("paneSize" in sample) }).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    expect([info.width, info.height]).toEqual(sample.expectedSize);
    expect(data.length).toBeLessThanOrEqual(raster.byteBudget);
    data.subarray(0, 4).forEach((channel, axis) => expect(Math.abs(channel - raster.rgba[axis])).toBeLessThanOrEqual(1));
  }
});

describe("a request without lights", () => {
  it("draws a line drawing, as the CAD view export asks for one", async () => {
    const scene = new Scene();
    scene.add(new Mesh(new BoxGeometry(1, 1, 1), new MeshStandardMaterial()));
    const camera = fixtureCamera();
    scene.updateMatrixWorld(true);
    const svg = await drawIconSvg(scene, camera, { assetUrl: "box", format: "svg", width: fixture.width, height: fixture.height, camera: { position: fixture.camera.position, target: fixture.camera.target, zoom: 1 }, drawing: { fill: false, background: false, visibleLines: true, hiddenLines: true, outlineLines: true } }, { stroke: null });
    const document = new DOMParser().parseFromString(svg, "image/svg+xml");
    expect(document.querySelector("parsererror")).toBeNull();
    expect(document.querySelectorAll("path").length).toBeGreaterThan(0);
  });
});
