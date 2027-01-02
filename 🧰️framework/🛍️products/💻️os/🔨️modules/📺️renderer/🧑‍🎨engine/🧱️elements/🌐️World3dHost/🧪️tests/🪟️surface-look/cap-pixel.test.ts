import { expect, test } from "bun:test";
import { resolve } from "node:path";
import outlineFixture from "./section-outline-progress.json";
import sectionNormals from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/✂️section-cut/🧪️tests/normal-scale.json";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";

test("authored section caps render distinct RGB pixels and keep their orientation across normal scales", async () => {
  const component = resolve(import.meta.dir, "../../📏️modelling/🟦️.tsx");
  const source = `import React, { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { Canvas, useFrame, useThree } from "@react-three/fiber";
import { DataTexture, InstancedBufferAttribute, Matrix4 } from "three";
import { World3dSectionClip } from ${JSON.stringify(component)};
function Scene({ revision, color, normal, hidden, dense, mixed, instances, textured, opacity = 1, height = 0, cameraZ = 5 }) {
  const group = useRef(null);
  const map = useMemo(() => textured ? new DataTexture(new Uint8Array(textured.width * textured.height * 4).fill(255), textured.width, textured.height) : null, [textured]);
  useEffect(() => {
    if (!map) return;
    map.needsUpdate = true;
    return () => map.dispose();
  }, [map]);
  const target = useRef(null);
  const batch = useRef(null);
  useLayoutEffect(() => {
    if (!instances || !batch.current) return;
    if (instances.replaceBuffer) batch.current.instanceMatrix = new InstancedBufferAttribute(new Float32Array(instances.translations.length * 16), 16);
    const transform = new Matrix4();
    instances.translations.forEach((point, index) => batch.current.setMatrixAt(index, transform.makeTranslation(...point)));
    batch.current.count = instances.count;
    batch.current.instanceMatrix.needsUpdate = true;
    batch.current.boundingSphere = null;
  }, [instances]);
  const [active, setActive] = useState(true);
  useLayoutEffect(() => { target.current = active ? group.current : null; }, [active]);
  window.setSectionActive = setActive;
  const get = useThree((state) => state.get);
  const gl = useThree((state) => state.gl);
  const scene = useThree((state) => state.scene);
  const camera = useThree((state) => state.camera);
  useLayoutEffect(() => {
    camera.position.set(0, 0, cameraZ);
    camera.lookAt(0, 0, 0);
    camera.updateMatrixWorld(true);
  }, [camera, cameraZ]);
  useFrame(() => {
    if (window.sectionDrawn !== revision) {
      window.sectionDrawn = revision;
      window.frames = 0;
    }
    window.frames++;
    window.renderer = gl;
    window.sectionCameraOrthographic = camera.isOrthographicCamera === true;
    window.sampleStencilIdentities = () => group.current.children.flatMap(solid =>
      solid.children.filter(object => object.userData.world3dSectionExempt).map(object => object.uuid));
    window.sampleSectionState = () => {
      const solid = group.current.children[0];
      const state = get();
      const hits = [{ object: solid, point: solid.position.clone().set(0, 0, 1) }];
      return {
        planes: solid.material.clippingPlanes?.length ?? 0,
        stencils: solid.children.filter(object => object.userData.world3dSectionExempt).length,
        picks: (state.events.filter?.(hits, state) ?? hits).length,
      };
    };
    if (textured) queueMicrotask(() => {
      if (window.sectionRequested === revision) window.textureAlphaFrames.push(window.samplePixel()[3]);
    });
    if (dense) queueMicrotask(() => {
      if (window.outlineHeight !== height || window.outlineFrames.at(-1)?.count) return;
      const line = scene.children.find(object => object.isLineSegments && object.userData.world3dSectionExempt);
      const positions = line?.geometry.getAttribute("position");
      const count = line?.visible ? positions?.count ?? 0 : 0;
      const cap = window.outlineFrames.length === 0 ? window.samplePixel() : undefined;
      window.outlineFrames.push({ count, z: count ? positions.getZ(0) : null, cap });
    });
  });
  const section = useMemo(() => ({ origin: [0,0,height], normal, cap: { tone: "secondary", color } }), [color, height, normal]);
  return <><group ref={group} visible={!hidden} userData={{world3dInstanceRoot:true}}>
    {instances ? <instancedMesh ref={batch} args={[undefined, undefined, instances.translations.length]} userData={{world3dSolid:true}}>
      <boxGeometry args={[2,2,2]} />
      <meshBasicMaterial color="#777777" transparent opacity={instances.opacity} depthWrite={false} />
    </instancedMesh> : (mixed?.opacities ?? [opacity]).map((alpha, index) => <mesh key={index} position={[mixed ? (2 * index - 1) * mixed.separation : 0, 0, 0]} userData={{world3dSolid:true}}>
      {dense ? <sphereGeometry args={[dense.radius, ...dense.segments]} /> : <boxGeometry args={[2,2,2]} />}
      <meshBasicMaterial color="#777777" map={map} transparent={alpha < 1} depthWrite={alpha >= 1} opacity={alpha} onUpdate={material => { material.needsUpdate = true; }} />
    </mesh>)}</group><World3dSectionClip section={section} groupRef={target} capHex={color} outlineHex="#000000" extent={4}/></>;
}
const root = createRoot(document.getElementById("root"));
window.showSection = ({ color, normal, hidden, dense, mixed, instances, textured, opacity = 1, height = 0, cameraZ = 5, orthographic = false }) => {
  const revision = (window.sectionRequested ?? 0) + 1;
  window.sectionRequested = revision;
  window.outlineFrames = [];
  window.textureAlphaFrames = [];
  window.outlineHeight = height;
  root.render(<Canvas key={orthographic ? "orthographic" : "perspective"} orthographic={orthographic} frameloop={dense || textured ? "demand" : "always"} gl={{stencil:true, preserveDrawingBuffer:true, antialias:false}} camera={{position:[0,0,5], fov:45, zoom:orthographic ? 8 : 1}}>
    <Scene revision={revision} color={color} normal={normal} hidden={hidden} dense={dense} mixed={mixed} instances={instances} textured={textured} opacity={opacity} height={height} cameraZ={cameraZ}/>
  </Canvas>);
};
window.samplePixel = (x=32) => { const gl=window.renderer.getContext(); const rgba=new Uint8Array(4); gl.readPixels(x,32,1,1,gl.RGBA,gl.UNSIGNED_BYTE,rgba); return Array.from(rgba); };
window.sampleSectionRaster = (reference) => {
  const gl = window.renderer.getContext();
  const pixels = new Uint8Array(gl.drawingBufferWidth * gl.drawingBufferHeight * 4);
  gl.readPixels(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
  if (reference === "empty") return pixels.every((value, index) => index % 4 !== 3 || value === 0);
  if (reference) window.sectionRasterReference = pixels;
  return pixels.every((value, index) => value === window.sectionRasterReference[index]);
};`;
  const build = await Bun.build({ entrypoints: ["cap-pixel-entry"], target: "browser", format: "esm", define: { "import.meta.vitest": "undefined" }, plugins: [{ name: "cap-pixel", setup(builder) {
    builder.onResolve({ filter: /\?url$/ }, () => ({ path: "data:text/javascript,", external: true }));
    builder.onResolve({ filter: /^cap-pixel-entry$/ }, () => ({ path: "cap-pixel-entry", namespace: "cap-pixel" }));
    builder.onLoad({ filter: /.*/, namespace: "cap-pixel" }, () => ({ contents: source, loader: "tsx", resolveDir: import.meta.dir }));
  } }] });
  expect(build.success, build.logs.map(String).join("\n")).toBe(true);
  const browser = process.env.WORLD3D_PIXEL_BROWSER === "webkit"
    ? await (await import("playwright")).webkit.launch({ headless: true, timeout: 45000 })
    : await launchChromium({ timeout: 60000, args: ["--ignore-gpu-blocklist"] });
  try {
    const page = await browser.newPage({ viewport: { width: 64, height: 64 }, deviceScaleFactor: 1 });
    await page.setContent('<style>html,body,#root{margin:0;width:64px;height:64px}</style><div id="root"></div>');
    const pageErrors: string[] = [];
    page.on("pageerror", (error) => pageErrors.push(error.message));
    await page.addScriptTag({ type: "module", content: await build.outputs[0]!.text() });
    try {
      await page.waitForFunction(() => typeof (globalThis as any).showSection === "function");
    } catch (error) {
      throw new Error(`The section fixture did not initialize: ${pageErrors.join("; ")}`, { cause: error });
    }
    const pixels: number[][] = [];
    for (const color of ["#E02040", "#12abcf"]) {
      await page.evaluate((value) => (globalThis as any).showSection({ color: value, normal: [0, 0, 1] }), color);
      await page.waitForFunction(() => (globalThis as any).sectionRequested === (globalThis as any).sectionDrawn && (globalThis as any).frames > 2);
      pixels.push(await page.evaluate(() => (globalThis as any).samplePixel()));
    }
    expect(pixels[0]![0]!).toBeGreaterThan(pixels[0]![1]! * 2);
    expect(pixels[1]![2]!).toBeGreaterThan(pixels[1]![0]! * 2);
    expect(pixels[0]).not.toEqual(pixels[1]);
    let stockPixel: number[] = [];
    for (const { active, sectionState } of outlineFixture.scopeTransitions) {
      await page.evaluate(active => (globalThis as any).setSectionActive(active), active);
      await page.waitForFunction(expected => {
        const actual = (globalThis as any).sampleSectionState();
        return actual.planes === expected.planes && actual.stencils === expected.stencils && actual.picks === expected.picks;
      }, sectionState, { polling: 100 });
      expect(await page.evaluate(() => (globalThis as any).sampleSectionState())).toEqual(sectionState);
      if (!active) stockPixel = await page.evaluate(() => (globalThis as any).samplePixel());
    }
    for (const opacities of outlineFixture.mixedCapViews.opacities) {
      const { separation, pixelSources } = outlineFixture.mixedCapViews;
      await page.evaluate(({ color, opacities, separation }) => (globalThis as any).showSection({ color, normal: [0, 0, 1], mixed: { opacities, separation } }),
        { color: outlineFixture.cap, opacities, separation });
      await page.waitForFunction(() => (globalThis as any).sectionRequested === (globalThis as any).sectionDrawn && (globalThis as any).frames > 2);
      for (const { x, sources } of pixelSources) {
        const { actual, expected } = await page.evaluate(({ x, color, alphas }) => {
          const canvas = document.createElement("canvas");
          canvas.width = canvas.height = 1;
          const context = canvas.getContext("2d")!;
          context.fillStyle = color;
          for (const alpha of alphas) {
            context.globalAlpha = alpha;
            context.fillRect(0, 0, 1, 1);
          }
          return { actual: (globalThis as any).samplePixel(x) as number[], expected: context.getImageData(0, 0, 1, 1).data[3]! };
        }, { x, color: outlineFixture.cap, alphas: sources.map(source => opacities[source]!) });
        expect(Math.abs(actual[3]! - expected), JSON.stringify({ x, opacities, actual, expected })).toBeLessThanOrEqual(1);
        expect(actual[0]!).toBeGreaterThan(actual[1]!);
      }
    }
    const { separation, opacities, retainedViewZ } = outlineFixture.mixedCapViews;
    await page.evaluate(({ color, opacities, separation, cameraZ }) => (globalThis as any).showSection({ color, normal: [0, 0, 1], mixed: { opacities, separation }, cameraZ }),
      { color: outlineFixture.cap, opacities: opacities[0]!, separation, cameraZ: retainedViewZ });
    await page.waitForFunction(() => (globalThis as any).sectionRequested === (globalThis as any).sectionDrawn && (globalThis as any).frames > 2);
    const retained = await page.evaluate(({ capPixel, stockPixel, opacities }) => {
      const canvas = document.createElement("canvas");
      canvas.width = canvas.height = 1;
      const context = canvas.getContext("2d")!;
      for (const pixel of [capPixel, stockPixel]) {
        context.fillStyle = `rgb(${pixel.slice(0, 3).join(",")})`;
        for (const opacity of opacities) {
          context.globalAlpha = opacity;
          context.fillRect(0, 0, 1, 1);
        }
      }
      return { actual: (globalThis as any).samplePixel() as number[], expected: Array.from(context.getImageData(0, 0, 1, 1).data) };
    }, { capPixel: pixels[0]!, stockPixel, opacities: opacities[0]! });
    expect(Math.abs(retained.actual[3]! - retained.expected[3]!), JSON.stringify(retained)).toBeLessThanOrEqual(1);
    for (let channel = 0; channel < 3; channel++) {
      expect(Math.abs(retained.actual[channel]! * 255 / retained.actual[3]! - retained.expected[channel]!)).toBeLessThanOrEqual(3);
    }
    const instanced = outlineFixture.instancedCapViews;
    for (const sample of instanced.cases) {
      await page.evaluate(({ color, instances }) => (globalThis as any).showSection({ color, normal: [0, 0, 1], instances }),
        { color: outlineFixture.cap, instances: { ...sample, opacity: instanced.opacity } });
      await page.waitForFunction(() => (globalThis as any).sectionRequested === (globalThis as any).sectionDrawn && (globalThis as any).frames > 2);
      const pixels = await page.evaluate(xs => xs.map(x => (globalThis as any).samplePixel(x) as number[]), instanced.pixelXs);
      for (const [index, rgba] of pixels.entries()) {
        const expected = Math.round(255 * (1 - (1 - instanced.opacity) ** sample.layers[index]!));
        expect(Math.abs(rgba[3]! - expected), JSON.stringify({ sample, x: instanced.pixelXs[index], rgba, expected })).toBeLessThanOrEqual(1);
      }
    }
    for (const { cameraZ, orthographic, objectOpacity, expectedLayers } of outlineFixture.partialCapViews) {
      await page.evaluate(({ color, cameraZ, orthographic, opacity }) => (globalThis as any).showSection({ color, normal: [0, 0, 1], cameraZ, orthographic, opacity }),
        { color: outlineFixture.cap, cameraZ, orthographic, opacity: objectOpacity });
      await page.waitForFunction(orthographic => (globalThis as any).sectionRequested === (globalThis as any).sectionDrawn && (globalThis as any).frames > 2 && (globalThis as any).sectionCameraOrthographic === orthographic, orthographic);
      expect(await page.evaluate(() => (globalThis as any).sectionCameraOrthographic)).toBe(orthographic);
      const { actual, expected } = await page.evaluate(({ opacity, layers, capPixel, stockPixel }) => {
        const canvas = document.createElement("canvas");
        canvas.width = canvas.height = 1;
        const context = canvas.getContext("2d")!;
        context.globalAlpha = opacity;
        for (const pixel of layers === 1 ? [capPixel] : [capPixel, stockPixel]) {
          context.fillStyle = `rgb(${pixel.slice(0, 3).join(",")})`;
          context.fillRect(0, 0, 1, 1);
        }
        return { actual: (globalThis as any).samplePixel() as number[], expected: Array.from(context.getImageData(0, 0, 1, 1).data) };
      }, { opacity: objectOpacity, layers: expectedLayers, capPixel: pixels[0]!, stockPixel });
      expect(Math.abs(actual[3]! - expected[3]!), JSON.stringify({ orthographic, cameraZ, actual, expected })).toBeLessThanOrEqual(1);
      for (let channel = 0; channel < 3; channel++) {
        expect(Math.abs(actual[channel]! * 255 / actual[3]! - expected[channel]!)).toBeLessThanOrEqual(3);
      }
    }
    for (const [index, normal] of [sectionNormals.direction, ...sectionNormals.normals].entries()) {
      await page.evaluate((direction) => (globalThis as any).showSection({ color: "#E02040", normal: direction }),
        [normal[0], normal[2], normal[1]]);
      await page.waitForFunction(() => (globalThis as any).sectionRequested === (globalThis as any).sectionDrawn && (globalThis as any).frames > 2);
      const center = await page.evaluate(() => (globalThis as any).samplePixel());
      expect(center[0]).toBeGreaterThan(center[1] * 2);
      expect(await page.evaluate(reference => (globalThis as any).sampleSectionRaster(reference), index === 0)).toBe(true);
    }
    await page.evaluate(() => (globalThis as any).showSection({ color: "#E02040", normal: [0, 0, 1], hidden: true }));
    await page.waitForFunction(() => (globalThis as any).sectionRequested === (globalThis as any).sectionDrawn && (globalThis as any).frames > 2);
    expect(await page.evaluate(() => (globalThis as any).sampleSectionRaster("empty"))).toBe(true);
    for (const { objectOpacity, centerAlpha } of outlineFixture.capOpacityTransitions) {
      await page.evaluate(({ color, opacity }) => (globalThis as any).showSection({ color, normal: [0, 0, 1], opacity }),
        { color: outlineFixture.cap, opacity: objectOpacity });
      await page.waitForFunction(() => (globalThis as any).sectionRequested === (globalThis as any).sectionDrawn && (globalThis as any).frames > 2);
      const center = await page.evaluate(() => (globalThis as any).samplePixel());
      expect(center[3]).toBe(centerAlpha);
      if (centerAlpha > 0) expect(center[0]).toBeGreaterThan(center[1] * 2);
    }
    await page.evaluate(({ color, texture }) => (globalThis as any).showSection({ color, normal: [0, 0, 1], textured: texture, opacity: texture.opacity }),
      { color: outlineFixture.cap, texture: outlineFixture.demandTexture });
    await page.waitForFunction(expected => Math.abs((globalThis as any).textureAlphaFrames.at(-1) - expected) <= 1, outlineFixture.demandTexture.expectedAlpha);
    const textureFrames = await page.evaluate(() => (globalThis as any).textureAlphaFrames as number[]);
    expect(textureFrames[0]).toBe(255);
    expect(textureFrames.length).toBeGreaterThan(2);

    let stencilIdentities: string[] | undefined;
    for (const height of [outlineFixture.firstHeight, outlineFixture.secondHeight]) {
      await page.evaluate(({ fixture, height }) => (globalThis as any).showSection({ color: fixture.cap, normal: [0, 0, 1], dense: fixture, height }),
        { fixture: outlineFixture, height });
      try {
        await page.waitForFunction(() => (globalThis as any).outlineFrames.at(-1)?.count > 0);
      } catch (error) {
        const observed = await page.evaluate(() => {
          const state = globalThis as any;
          return { frames: state.frames, first: state.outlineFrames[0], last: state.outlineFrames.at(-1) };
        });
        throw new Error(`Section outline did not finish: ${JSON.stringify(observed)}`, { cause: error });
      }
      const frames = await page.evaluate(() => (globalThis as any).outlineFrames) as { count: number; z: number | null; cap?: number[] }[];
      expect(frames[0]!.count).toBe(0);
      expect(frames[0]!.cap![0]!).toBeGreaterThan(frames[0]!.cap![1]! * 2);
      expect(frames.at(-1)!.z!).toBeCloseTo(height, 6);
      const activeStencils = await page.evaluate(() => (globalThis as any).sampleStencilIdentities() as string[]);
      expect(activeStencils).toHaveLength(2);
      if (stencilIdentities) expect(activeStencils).toEqual(stencilIdentities);
      stencilIdentities = activeStencils;
    }
  } finally { await browser.close(); }
}, 220000);
