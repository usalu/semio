// @vitest-environment node
/** 🖍️ Sharp and three.js confirm the shared raster expectations; Chromium at device pixel ratio 2 runs the React compositor against them. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { build } from "esbuild";
import sharp from "sharp";
import * as THREE from "three";
import { describe, expect, it } from "vitest";

import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️";
import { iconRasterPlan, iconRasterPreviewSize } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖼️raster/🟦️.ts";

const host = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const react = resolve(host, "../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖼️raster/🟦️.ts");
const fixture = JSON.parse(readFileSync(resolve(host, "🧪️tests/🧫️fixtures/📤️raster-export/🔣️.json"), "utf8"));

describe("🖍️ Icon raster export", () => {
  it("bounds preview pixels while keeping the shot proportions", () => {
    for (const { shot, preview } of fixture.previewSizes) {
      expect(iconRasterPreviewSize(shot[0], shot[1])).toEqual(preview);
    }
  });

  it("rasterizes the fixture lines on the same pixels at odd and even sizes", async () => {
    for (const row of fixture.drawings) {
      const { data, info } = await sharp(Buffer.from(row.svg)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([info.width, info.height], row.name).toEqual([row.width, row.height]);
      const alpha = (x: number, y: number) => data[(y * info.width + x) * 4 + 3]!;
      for (const probe of row.probes) expect(Math.abs(alpha(probe.at[0], probe.at[1]) - probe.alpha), `${row.name} ${probe.at}`).toBeLessThanOrEqual(1);
      const [left, top, right, bottom] = row.diagonal.region;
      let ink = 0;
      for (let y = top; y < Math.min(bottom, info.height); y++) for (let x = left; x < right; x++) ink += alpha(x, y) / 255;
      expect(Math.abs(ink - row.diagonal.ink), `${row.name} diagonal ${ink}`).toBeLessThanOrEqual(row.diagonal.tolerance);
    }
  });

  it("averages surface samples in linear light", () => {
    for (const row of fixture.surfaces) {
      const sum = new THREE.Color(0, 0, 0);
      let coverage = 0;
      for (const [red, green, blue, alpha] of row.samples) {
        if (alpha === 0) continue;
        const color = new THREE.Color().setRGB(red / 255, green / 255, blue / 255, THREE.SRGBColorSpace);
        sum.r += color.r * alpha / 255;
        sum.g += color.g * alpha / 255;
        sum.b += color.b * alpha / 255;
        coverage += alpha / 255;
      }
      const mean = coverage === 0 ? [0, 0, 0] : sum.multiplyScalar(1 / coverage).getRGB({ r: 0, g: 0, b: 0 }, THREE.SRGBColorSpace);
      const [r, g, b] = Array.isArray(mean) ? mean : [mean.r, mean.g, mean.b].map((channel) => channel * 255);
      const found = [r!, g!, b!, (coverage / row.samples.length) * 255];
      for (const [index, expected] of row.rgba.entries()) expect(Math.abs(Math.round(found[index]!) - expected), `${row.name} ${found}`).toBeLessThanOrEqual(1);
    }
  });

  it("splits React requests into the same layers as WGPU", () => {
    for (const row of fixture.plans) {
      const plan = iconRasterPlan(row.request);
      expect([plan.surfaces, plan.surfaceOpacity, plan.background !== null, plan.ellipse], row.name).toEqual([row.surfaces, row.opacity, row.background !== null, row.ellipse]);
      expect(plan.sections.includes("fills"), row.name).toBe(row.vectorFill);
      expect(plan.sections).not.toContain("background");
    }
  });

  it("renders React surfaces and lines at the exact size, independent of the device pixel ratio", async () => {
    const bundle = await build({
      stdin: { contents: `export * from ${JSON.stringify(react)}; export * as THREE from "three";`, resolveDir: host, loader: "ts" },
      bundle: true,
      write: false,
      format: "iife",
      globalName: "rasterHarness",
      platform: "browser",
    });
    const browser = await launchChromium({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
    try {
      const page = await browser.newPage({ deviceScaleFactor: 2 });
      await page.addScriptTag({ content: bundle.outputFiles[0]!.text });
      await page.evaluate(() => {
        HTMLCanvasElement.prototype.toDataURL = () => { throw new Error("Synchronous PNG encoding blocks the editor"); };
      });
      const decode = async (url: string) => {
        const { data, info } = await sharp(Buffer.from(url.split(",")[1]!, "base64")).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
        return { width: info.width, height: info.height, at: (x: number, y: number) => [...data.subarray((y * info.width + x) * 4, (y * info.width + x) * 4 + 4)] };
      };
      const shoot = (shot: { width: number; height: number; right?: number; light?: unknown; vector?: string; request?: unknown; hidden?: boolean }) =>
        page.evaluate(async ({ width, height, right, light, vector, request, hidden }: any) => {
          const harness = (globalThis as any).rasterHarness;
          const { THREE } = harness;
          const plan = harness.iconRasterPlan(request ?? (vector ? { drawing: { fill: false } } : {}));
          let surfaces = null;
          if (light) {
            const scene = new THREE.Scene();
            const left = -width / 4;
            const geometry = new THREE.PlaneGeometry(right - width / 2 - left, height / 2).translate((left + right - width / 2) / 2, 0, 0);
            const mesh = new THREE.Mesh(geometry, new THREE.MeshStandardMaterial({ color: light.color, emissive: light.emissive, emissiveIntensity: light.emissiveIntensity }));
            mesh.userData["semio.sourceLayer"] = "walls";
            scene.add(mesh);
            const sun = new THREE.DirectionalLight("#ffffff", light.sunIntensity);
            sun.position.set(0, 0, 1);
            scene.add(new THREE.AmbientLight("#ffffff", light.ambientIntensity), sun);
            const camera = new THREE.OrthographicCamera(-width / 2, width / 2, height / 2, -height / 2, 0.1, 100);
            camera.position.set(0, 0, 10);
            surfaces = harness.renderIconSurfaces(scene, camera, width, height, false, undefined, undefined, hidden ? new Set(["walls"]) : undefined);
          }
          const empty = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"/>`;
          return harness.composeIconRaster(plan, surfaces, vector ?? empty, width, height) as Promise<string>;
        }, shot);

      for (const row of fixture.drawings) {
        const image = await decode(await shoot({ width: row.width, height: row.height, vector: row.svg }));
        expect([image.width, image.height], row.name).toEqual([row.width, row.height]);
        const reference = await sharp(Buffer.from(row.svg)).ensureAlpha().raw().toBuffer();
        for (const probe of row.probes) {
          const [x, y] = probe.at;
          expect(Math.abs(image.at(x, y)[3]! - reference[(y * row.width + x) * 4 + 3]!), `${row.name} ${probe.at}`).toBeLessThanOrEqual(2);
        }
      }
      for (const row of fixture.lit) {
        const image = await decode(await shoot({ width: 33, height: 21, right: 24, light: row }));
        for (const [channel, expected] of row.rgba.entries()) expect(Math.abs(image.at(16, 10)[channel]! - expected), `${row.name} ${image.at(16, 10)}`).toBeLessThanOrEqual(1);
        expect(image.at(0, 0), "transparent export").toEqual([0, 0, 0, 0]);
      }
      const hidden = await decode(await shoot({ width: 33, height: 21, right: 24, light: fixture.lit[0], hidden: true }));
      expect(hidden.at(16, 10)).toEqual([0, 0, 0, 0]);
      const coverage: number[] = [];
      for (const fraction of fixture.silhouette.fractions) {
        const image = await decode(await shoot({ width: 32, height: 20, right: fixture.silhouette.column + fraction, light: fixture.lit[0] }));
        coverage.push(image.at(fixture.silhouette.column, 10)[3]!);
      }
      expect(coverage).toEqual([...coverage].sort((left, right) => left - right));
      expect(coverage.at(-1)!).toBeGreaterThan(coverage[0]!);
      const masked = await decode(await shoot({ width: 33, height: 21, request: { background: "#102030", shape: "ellipse" } }));
      expect(masked.at(0, 0)[3]).toBe(0);
      expect(masked.at(16, 10)).toEqual([16, 32, 48, 255]);

      const retired = await page.evaluate(async () => {
        await new Promise((resolve) => setTimeout(resolve, 1200));
        const harness = (globalThis as any).rasterHarness;
        const { THREE } = harness;
        const contexts: WebGL2RenderingContext[] = [];
        const getContext = HTMLCanvasElement.prototype.getContext;
        HTMLCanvasElement.prototype.getContext = function (this: HTMLCanvasElement, ...args: unknown[]) {
          const context = Reflect.apply(getContext, this, args);
          if (context instanceof WebGL2RenderingContext) contexts.push(context);
          return context;
        } as typeof getContext;
        try {
          harness.renderIconSurfaces(new THREE.Scene(), new THREE.OrthographicCamera(-1, 1, 1, -1, 0.1, 10), 1, 1, false);
        } finally {
          HTMLCanvasElement.prototype.getContext = getContext;
        }
        await new Promise((resolve) => setTimeout(resolve, 1200));
        return contexts.length > 0 && contexts.every((context) => context.isContextLost());
      });
      expect(retired).toBe(true);

      const cancelledDuringEncoding = await page.evaluate(async () => {
        const harness = (globalThis as any).rasterHarness;
        const toBlob = HTMLCanvasElement.prototype.toBlob;
        const controller = new AbortController();
        const cancellation = new Error("cancel raster");
        HTMLCanvasElement.prototype.toBlob = function (callback, ...options) {
          toBlob.call(this, (blob) => {
            controller.abort(cancellation);
            callback(blob);
          }, ...options);
        };
        try {
          const vector = '<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>';
          await harness.composeIconRaster(harness.iconRasterPlan({}), null, vector, 1, 1, 96, controller.signal);
          return false;
        } catch (error) {
          return error === cancellation;
        } finally {
          HTMLCanvasElement.prototype.toBlob = toBlob;
        }
      });
      expect(cancelledDuringEncoding).toBe(true);
    } finally {
      await browser.close();
    }
  }, 120_000);
});
