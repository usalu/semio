/** 📏️ Sheet size, drawing scale, line scale and PNG density of the React renderer, confirmed by librsvg and libvips through sharp. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import * as THREE from "three";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import type { IconRenderRequest } from "@semio-tech/ui-styling";

import { iconRenderCameraPose } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx";
import { drawIconSvg } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts";
import { declareIconPngDensity } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖼️raster/🟦️.ts";
import schema from "../../🧬️schema/📤️export-request/🔣️.json" with { type: "json" };
import fixture from "../🧫️fixtures/📏️sheet/🔣️.json" with { type: "json" };

type Case = { name: string; width: number; height: number; resolution?: number; scale?: number; millimetres: number[]; pixelsPerMetre: number; lineScale: number; pixelsPerModelUnit?: number };

function request(sheet: Case): IconRenderRequest {
  return {
    assetUrl: "model.glb",
    format: "svg",
    camera: { position: [0, -10, 0], target: [0, 0, 0], up: [0, 0, 1], zoom: 20, projection: "orthographic" },
    lights: { sunAzimuth: 45, sunElevation: 35, sunIntensity: 1, ambientIntensity: 1 },
    width: sheet.width,
    height: sheet.height,
    ...(sheet.resolution === undefined ? {} : { resolution: sheet.resolution }),
    ...(sheet.scale === undefined ? {} : { scale: sheet.scale }),
    drawing: { fill: false, visibleWidth: 2 },
  };
}

describe("📏️ Sheet", () => {
  for (const sheet of fixture.cases as Case[]) {
    const scene = new THREE.Scene();
    scene.add(new THREE.Mesh(new THREE.BoxGeometry(1, 1, 1), new THREE.MeshStandardMaterial()));
    const camera = new THREE.OrthographicCamera(sheet.width / -2, sheet.width / 2, sheet.height / 2, sheet.height / -2, 0.1, 100);
    camera.position.set(0, -10, 0);
    camera.up.set(0, 0, 1);
    camera.lookAt(0, 0, 0);
    camera.zoom = 20;
    camera.updateProjectionMatrix();

    test(`${sheet.name}: millimetres, pixels and line widths`, async () => {
      const svg = await drawIconSvg(scene, camera, request(sheet), { stroke: "#000000" });
      const size = svg.match(/ width="([\d.]+)mm" height="([\d.]+)mm"/)!;
      expect([Number(size[1]), Number(size[2])]).toEqual(sheet.millimetres);
      expect(svg).toContain(`viewBox="${-sheet.width / 2} ${-sheet.height / 2} ${sheet.width} ${sheet.height}"`);
      expect(Number(svg.match(/id="visible-lines"[^>]*? stroke-width="([\d.]+)"/)![1])).toBe(2 * sheet.lineScale);
      const points = await sharp(Buffer.from(svg), { density: 72 }).metadata();
      expect(Math.abs(points.width! - (sheet.width / (sheet.resolution ?? 96)) * 72)).toBeLessThanOrEqual(1);
      expect(Math.abs(points.height! - (sheet.height / (sheet.resolution ?? 96)) * 72)).toBeLessThanOrEqual(1);
    });

    test(`${sheet.name}: drawing scale replaces the zoom of a parallel camera`, () => {
      const pose = iconRenderCameraPose(request(sheet), scene);
      expect(pose.zoom).toBeCloseTo(sheet.pixelsPerModelUnit ?? 20, 9);
      const fitted = iconRenderCameraPose({ ...request(sheet), fit: { enabled: true, padding: 1.25 } }, scene);
      expect(fitted.target).toEqual([0, 0, 0]);
      if (sheet.pixelsPerModelUnit !== undefined) expect(fitted.zoom).toBeCloseTo(sheet.pixelsPerModelUnit, 9);
      const perspective = request(sheet);
      expect(iconRenderCameraPose({ ...perspective, camera: { ...perspective.camera, projection: "perspective" } }, scene).zoom).toBe(20);
    });

    test(`${sheet.name}: PNG density`, async () => {
      const png = await sharp({ create: { width: 2, height: 2, channels: 4, background: "#123456" } }).png().toBuffer();
      const declared = Buffer.from(await (await declareIconPngDensity(new Blob([png]), sheet.resolution ?? 96)).arrayBuffer());
      const at = declared.indexOf("pHYs");
      expect([declared.readUInt32BE(at + 4), declared.readUInt32BE(at + 8), declared[at + 12]]).toEqual([sheet.pixelsPerMetre, sheet.pixelsPerMetre, 1]);
      expect(declared.indexOf("pHYs", at + 4)).toBe(-1);
      expect((await sharp(declared, { failOn: "warning" }).metadata()).density).toBe(sheet.resolution ?? 96);
      expect([...(await sharp(declared).raw().toBuffer()).subarray(0, 4)]).toEqual([0x12, 0x34, 0x56, 255]);
    });
  }

  test("density reads only chunk headers and preserves all other bytes", async () => {
    const png = await sharp({ create: { width: 128, height: 128, channels: 4, background: "#123456" } }).png().toBuffer();
    const source = Buffer.from(await (await declareIconPngDensity(new Blob([png]), 72)).arrayBuffer());
    const reads: number[] = [];
    class TrackedBlob extends Blob {
      override slice(start?: number, end?: number, contentType?: string): Blob {
        const part = super.slice(start, end, contentType);
        const read = part.arrayBuffer.bind(part);
        part.arrayBuffer = () => { reads.push(part.size); return read(); };
        return part;
      }
      override arrayBuffer(): Promise<ArrayBuffer> { throw new Error("whole PNG read"); }
    }
    const declared = Buffer.from(await (await declareIconPngDensity(new TrackedBlob([source]), 300)).arrayBuffer());
    const chunks = (bytes: Buffer) => {
      const result: { type: string; bytes: Buffer }[] = [];
      for (let at = 8; at < bytes.length;) {
        const end = at + 12 + bytes.readUInt32BE(at);
        result.push({ type: bytes.toString("ascii", at + 4, at + 8), bytes: bytes.subarray(at, end) });
        at = end;
      }
      return result;
    };
    const before = chunks(source), after = chunks(declared);
    expect(after.filter((chunk) => chunk.type !== "pHYs")).toEqual(before.filter((chunk) => chunk.type !== "pHYs"));
    expect(after.map((chunk) => chunk.type).indexOf("pHYs")).toBe(after.map((chunk) => chunk.type).indexOf("IHDR") + 1);
    expect(after.filter((chunk) => chunk.type === "pHYs")).toHaveLength(1);
    expect(Math.max(...reads)).toBeLessThanOrEqual(8);
    expect((await sharp(declared, { failOn: "warning" }).metadata()).density).toBe(300);
  });

  test("density scanning rejects truncated chunks and cancels pending reads", async () => {
    await expect(declareIconPngDensity(new Blob([new Uint8Array(12)]), 96)).rejects.toThrow("Truncated PNG chunk");
    const controller = new AbortController();
    class SlowBlob extends Blob {
      override slice(start?: number, end?: number, contentType?: string): Blob {
        const part = super.slice(start, end, contentType);
        part.arrayBuffer = () => new Promise(() => {});
        return part;
      }
    }
    const pending = declareIconPngDensity(new SlowBlob([new Uint8Array(20)]), 96, controller.signal);
    controller.abort(new Error("cancelled"));
    await expect(pending).rejects.toThrow("cancelled");
  });

  test("the request schema bounds resolution and scale", () => {
    const valid = request(fixture.cases[1] as Case);
    expect(validateJsonSchemaSubset(schema, valid)).toEqual([]);
    for (const invalid of fixture.rejected) expect(validateJsonSchemaSubset(schema, { ...valid, ...invalid }).length, JSON.stringify(invalid)).toBeGreaterThan(0);
  });
});
