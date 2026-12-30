import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";

test("authored section caps render distinct RGB pixels", async () => {
  const component = resolve(import.meta.dir, "../../📏️modelling/🟦️.tsx");
  const source = `import React, { useRef } from "react";
import { createRoot } from "react-dom/client";
import { Canvas, useFrame, useThree } from "@react-three/fiber";
import { World3dSectionClip } from ${JSON.stringify(component)};
function Scene({ color }) {
  const group = useRef(null);
  const gl = useThree((state) => state.gl);
  useFrame(() => { window.frames = (window.frames || 0) + 1; window.renderer = gl; });
  const section = { origin: [0,0,0], normal: [0,0,1], cap: { tone: "secondary", color } };
  return <><group ref={group} userData={{world3dInstanceRoot:true}}><mesh userData={{world3dSolid:true}}><boxGeometry args={[2,2,2]} /><meshBasicMaterial color="#777777" /></mesh></group><World3dSectionClip section={section} groupRef={group} capHex={color} outlineHex="#000000" extent={4}/></>;
}
const root = createRoot(document.getElementById("root"));
window.showColor = (color) => { window.frames=0; root.render(<Canvas gl={{stencil:true, preserveDrawingBuffer:true, antialias:false}} camera={{position:[0,0,5], fov:45}}><Scene color={color}/></Canvas>); };
window.samplePixel = () => { const gl=window.renderer.getContext(); const rgba=new Uint8Array(4); gl.readPixels(32,32,1,1,gl.RGBA,gl.UNSIGNED_BYTE,rgba); return Array.from(rgba); };`;
  const build = await Bun.build({ entrypoints: ["cap-pixel-entry"], target: "browser", format: "esm", define: { "import.meta.vitest": "undefined" }, plugins: [{ name: "cap-pixel", setup(builder) {
    builder.onResolve({ filter: /\?url$/ }, () => ({ path: "data:text/javascript,", external: true }));
    builder.onResolve({ filter: /^cap-pixel-entry$/ }, () => ({ path: "cap-pixel-entry", namespace: "cap-pixel" }));
    builder.onLoad({ filter: /.*/, namespace: "cap-pixel" }, () => ({ contents: source, loader: "tsx", resolveDir: import.meta.dir }));
  } }] });
  expect(build.success, build.logs.map(String).join("\n")).toBe(true);
  const browser = await launchChromium({ args: ["--ignore-gpu-blocklist"] });
  try {
    const page = await browser.newPage({ viewport: { width: 64, height: 64 }, deviceScaleFactor: 1 });
    await page.setContent('<style>html,body,#root{margin:0;width:64px;height:64px}</style><div id="root"></div>');
    await page.addScriptTag({ type: "module", content: await build.outputs[0]!.text() });
    const pixels: number[][] = [];
    for (const color of ["#E02040", "#12abcf"]) {
      await page.evaluate((value) => (globalThis as any).showColor(value), color);
      await page.waitForFunction(() => (globalThis as any).frames > 8);
      pixels.push(await page.evaluate(() => (globalThis as any).samplePixel()));
    }
    expect(pixels[0]![0]!).toBeGreaterThan(pixels[0]![1]! * 2);
    expect(pixels[1]![2]!).toBeGreaterThan(pixels[1]![0]! * 2);
    expect(pixels[0]).not.toEqual(pixels[1]);
  } finally { await browser.close(); }
}, 120000);
