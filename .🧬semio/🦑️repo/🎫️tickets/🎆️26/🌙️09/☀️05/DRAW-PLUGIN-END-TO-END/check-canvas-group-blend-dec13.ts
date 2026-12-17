/** 🧪 Validate ordered GPU group compositing against Chromium's Canvas blend implementation. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { repoCacheDirectory } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts";

const shader = await Bun.file(resolve(import.meta.dir, "canvas-group-blend-dec13.wgsl")).text();
const fixture = await Bun.file(resolve(import.meta.dir, "canvas-group-blend-cases-dec13.json")).json();
const normalGroupSource = await Bun.file(resolve("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎨️shaders/✨️world3d-effect-shaders/🦀️.rs")).text();
const normalGroupShader = normalGroupSource.split('pub const GROUP_COMPOSITE_SHADER: &str = r#"')[1]?.split('"#;')[0];
if (!normalGroupShader) throw Error("missing renderer group alpha shader");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(), "tools", "ms-playwright");
const { chromium } = await import("playwright");
const browser = await chromium.launch({ headless: true, executablePath: process.env.DRAW_ORACLE_CHROMIUM,
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--renderer-process-limit=1",
    "--enable-unsafe-webgpu", "--use-webgpu-adapter=swiftshader"] });
try {
  const page = await browser.newPage();
  await page.route("http://127.0.0.1/", route => route.fulfill({ contentType: "text/html", body: "<!doctype html>" }));
  await page.goto("http://127.0.0.1/");
  const result = await page.evaluate(async ({ shader, fixture, normalGroupShader }) => {
    const gpu = (navigator as any).gpu;
    const adapter = await gpu?.requestAdapter();
    if (!adapter) throw Error("missing WebGPU adapter");
    const device = await adapter.requestDevice();
    const tex = (globalThis as any).GPUTextureUsage;
    const buf = (globalThis as any).GPUBufferUsage;
    const gpuRead = (globalThis as any).GPUMapMode.READ;
    device.pushErrorScope("validation");
    device.pushErrorScope("out-of-memory");
    const module = device.createShaderModule({ code: shader });
    const compilation = await module.getCompilationInfo();
    if (compilation.messages.some((item: any) => item.type === "error")) throw Error(JSON.stringify(compilation.messages));

    const context = () => {
      const canvas = new OffscreenCanvas(1, 1);
      const context = canvas.getContext("2d", { willReadFrequently: true });
      if (!context) throw Error("no Canvas2D reference context");
      return context;
    };
    const reference = context(), sourceCanvas = context();
    const put = (context: OffscreenCanvasRenderingContext2D, color: number[]) =>
      context.putImageData(new ImageData(Uint8ClampedArray.from(color), 1, 1), 0, 0);
    const premultipliedReference = (background: number[], groups: any[]) => {
      put(reference, background);
      for (const { source, mode, opacity } of groups) {
        put(sourceCanvas, source);
        reference.globalCompositeOperation = fixture.modes[mode];
        if (reference.globalCompositeOperation !== fixture.modes[mode]) throw Error("Canvas blend unsupported");
        reference.globalAlpha = opacity;
        reference.drawImage(sourceCanvas.canvas, 0, 0);
      }
      const rgba = [...reference.getImageData(0, 0, 1, 1).data];
      return rgba.map((channel, i) => i === 3 ? channel : Math.round(channel * rgba[3] / 255));
    };
    const linear = (x: number) => x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
    const encode = (x: number) => x <= 0.0031308 ? 12.92 * x : 1.055 * x ** (1 / 2.4) - 0.055;
    const byte = (x: number) => Math.round(Math.max(0, Math.min(1, x)) * 255);
    const texturePixel = (rgba: number[], srgb: boolean) => {
      const alpha = rgba[3] / 255;
      return rgba.map((channel, i) => i === 3 ? channel : byte(srgb ? encode(linear(channel / 255) * alpha) : channel / 255 * alpha));
    };
    const comparePixel = (rgba: number[], srgb: boolean) => {
      const alpha = rgba[3] / 255;
      if (!srgb || alpha === 0) return rgba;
      return rgba.map((channel, i) => i === 3 ? channel : byte(encode(linear(channel / 255) / alpha) * alpha));
    };
    const setParameters = (range: ArrayBuffer, opacity: number, mode: number, x: number, y: number) => {
      const view = new DataView(range);
      view.setFloat32(0, opacity, true);
      view.setUint32(4, mode, true);
      view.setUint32(8, x, true);
      view.setUint32(12, y, true);
    };
    const parameters = (opacity: number, mode: number, x: number, y: number) => {
      const uniform = device.createBuffer({ size: 16, usage: buf.UNIFORM, mappedAtCreation: true });
      setParameters(uniform.getMappedRange(), opacity, mode, x, y);
      uniform.unmap();
      return uniform;
    };
    const run = async (srgb: boolean, bgra = false) => {
      const format = bgra ? "bgra8unorm" : "rgba8unorm";
      const viewFormat = srgb ? format + "-srgb" : format;
      const swapChannels = (pixel: number[]) => bgra ? [pixel[2], pixel[1], pixel[0], pixel[3]] : pixel;
      const fragment = (globalThis as any).GPUShaderStage.FRAGMENT;
      const bindingLayout = device.createBindGroupLayout({ entries: [
        { binding: 0, visibility: fragment, texture: { sampleType: "unfilterable-float" } },
        { binding: 1, visibility: fragment, texture: { sampleType: "unfilterable-float" } },
        { binding: 2, visibility: fragment, buffer: { type: "uniform", minBindingSize: 16 } },
      ] });
      const pipeline = device.createRenderPipeline({
        layout: device.createPipelineLayout({ bindGroupLayouts: [bindingLayout] }),
        vertex: { module, entryPoint: "vs_main" },
        fragment: { module, entryPoint: "fs_main", constants: { ATTACHMENT_LINEAR_SRGB: srgb ? 1 : 0 }, targets: [{ format: viewFormat }] },
      });
      const textures: any[] = [], buffers: any[] = [];
      const makeTexture = (width: number, height: number, usage: number) => {
        const texture = device.createTexture({
          size: [width, height], format, viewFormats: srgb ? [viewFormat] : [], usage,
        });
        textures.push(texture);
        return texture;
      };
      const upload = (texture: any, width: number, height: number, pixels: number[][]) =>
        device.queue.writeTexture({ texture }, Uint8Array.from(pixels.flatMap(pixel => swapChannels(texturePixel(pixel, srgb)))),
          { bytesPerRow: width * 4, rowsPerImage: height }, [width, height]);
      const close = (encoder: any, target: any, source: any, scratch: any, x: number, y: number, w: number, h: number,
        mode: number, opacity: number, sharedParams?: any) => {
        encoder.copyTextureToTexture({ texture: target, origin: [x, y] }, { texture: scratch }, [w, h]);
        const uniform = sharedParams ?? parameters(opacity, mode, x, y);
        if (sharedParams) {
          const values = new ArrayBuffer(16);
          setParameters(values, opacity, mode, x, y);
          device.queue.writeBuffer(sharedParams, 0, values);
        } else {
          buffers.push(uniform);
        }
        const binding = device.createBindGroup({ layout: bindingLayout, entries: [
          { binding: 0, resource: source.createView({ format: viewFormat }) },
          { binding: 1, resource: scratch.createView({ format: viewFormat }) },
          { binding: 2, resource: { buffer: uniform } },
        ] });
        const pass = encoder.beginRenderPass({ colorAttachments: [
          { view: target.createView({ format: viewFormat }), loadOp: "load", storeOp: "store" },
        ] });
        pass.setPipeline(pipeline);
        pass.setBindGroup(0, binding);
        pass.setScissorRect(x, y, w, h);
        pass.draw(3);
        pass.end();
      };
      const readback = (encoder: any, texture: any, width: number, height: number) => {
        const stride = Math.ceil(width * 4 / 256) * 256;
        const buffer = device.createBuffer({ size: stride * height, usage: buf.COPY_DST | buf.MAP_READ });
        buffers.push(buffer);
        encoder.copyTextureToBuffer({ texture }, { buffer, bytesPerRow: stride }, [width, height]);
        return { buffer, width, height, stride };
      };
      const pixels = async ({ buffer, width, height, stride }: any) => {
        await buffer.mapAsync(gpuRead);
        const bytes = new Uint8Array(buffer.getMappedRange());
        const raw = Array.from({ length: width * height }, (_, i) => {
          const offset = Math.floor(i / width) * stride + i % width * 4;
          return [...bytes.slice(offset, offset + 4)];
        });
        buffer.unmap();
        return raw.map(rgba => comparePixel(swapChannels(rgba), srgb));
      };
      try {
        const width = fixture.modes.length, height = fixture.cases.length;
        const target = makeTexture(width, height, tex.COPY_DST | tex.COPY_SRC | tex.RENDER_ATTACHMENT);
        const source = makeTexture(width, height, tex.COPY_DST | tex.TEXTURE_BINDING);
        const scratch = makeTexture(1, 1, tex.COPY_DST | tex.TEXTURE_BINDING);
        upload(target, width, height, fixture.cases.flatMap((test: any) => fixture.modes.map(() => test.backdrop)));
        upload(source, width, height, fixture.cases.flatMap((test: any) => fixture.modes.map(() => test.source)));
        const commands = device.createCommandEncoder();
        const expected = fixture.cases.flatMap((test: any, y: number) =>
          fixture.modes.map((mode: string, x: number) => {
            close(commands, target, source, scratch, x, y, 1, 1, x, test.opacity);
            return { name: test.name + "/" + mode,
              rgba: premultipliedReference(test.backdrop, [{ source: test.source, mode: x, opacity: test.opacity }]) };
          }));
        const batch = readback(commands, target, width, height);
        const sequenceTarget = makeTexture(2, 1, tex.COPY_DST | tex.COPY_SRC | tex.RENDER_ATTACHMENT);
        const { sequence } = fixture;
        upload(sequenceTarget, 2, 1, [sequence.untouched, sequence.backdrop]);
        const sharedTarget = makeTexture(2, 1, tex.COPY_DST | tex.COPY_SRC | tex.RENDER_ATTACHMENT);
        upload(sharedTarget, 2, 1, [sequence.untouched, sequence.backdrop]);
        const sharedParams = device.createBuffer({ size: 16, usage: buf.UNIFORM | buf.COPY_DST });
        buffers.push(sharedParams);
        const sequenceLayers = sequence.groups.map((item: any) => {
          const layer = makeTexture(2, 1, tex.COPY_DST | tex.TEXTURE_BINDING);
          upload(layer, 2, 1, [[0, 0, 0, 0], item.source]);
          close(commands, sequenceTarget, layer, scratch, 1, 0, 1, 1, item.mode, item.opacity);
          close(commands, sharedTarget, layer, scratch, 1, 0, 1, 1, item.mode, item.opacity, sharedParams);
          return layer;
        });
        const sequenceBatch = readback(commands, sequenceTarget, 2, 1);
        const sharedBatch = readback(commands, sharedTarget, 2, 1);
        const nested = fixture.nested;
        const parent = makeTexture(4, 1, tex.COPY_DST | tex.COPY_SRC | tex.RENDER_ATTACHMENT);
        const outer = makeTexture(4, 1, tex.COPY_DST | tex.COPY_SRC | tex.RENDER_ATTACHMENT | tex.TEXTURE_BINDING);
        const inner = makeTexture(4, 1, tex.COPY_DST | tex.TEXTURE_BINDING);
        const twoPixelScratch = makeTexture(2, 1, tex.COPY_DST | tex.TEXTURE_BINDING);
        upload(parent, 4, 1, nested.backdrop);
        upload(outer, 4, 1, nested.outerBase);
        upload(inner, 4, 1, nested.innerSource);
        close(commands, outer, inner, twoPixelScratch, 1, 0, 2, 1, nested.inner.mode, nested.inner.opacity);
        close(commands, parent, outer, twoPixelScratch, 1, 0, 2, 1, nested.outer.mode, nested.outer.opacity);
        const nestedBatch = readback(commands, parent, 4, 1);
        device.queue.submit([commands.finish()]);
        const serialTarget = makeTexture(2, 1, tex.COPY_DST | tex.COPY_SRC | tex.RENDER_ATTACHMENT);
        upload(serialTarget, 2, 1, [sequence.untouched, sequence.backdrop]);
        for (const [index, item] of sequence.groups.entries()) {
          const closure = device.createCommandEncoder();
          close(closure, serialTarget, sequenceLayers[index], scratch, 1, 0, 1, 1, item.mode, item.opacity, sharedParams);
          device.queue.submit([closure.finish()]);
        }
        const readSerial = device.createCommandEncoder();
        const serialBatch = readback(readSerial, serialTarget, 2, 1);
        device.queue.submit([readSerial.finish()]);
        const output = [...await pixels(batch), ...await pixels(sequenceBatch), ...await pixels(nestedBatch), ...await pixels(serialBatch)];
        let linearPath = null;
        if (srgb) {
          const test = fixture.cases.find((item: any) => item.name === "group-opacity");
          const linearTarget = makeTexture(1, 1, tex.COPY_DST | tex.COPY_SRC | tex.RENDER_ATTACHMENT);
          const linearSource = makeTexture(1, 1, tex.COPY_DST | tex.TEXTURE_BINDING);
          upload(linearTarget, 1, 1, [test.backdrop]);
          upload(linearSource, 1, 1, [test.source]);
          const normalModule = device.createShaderModule({ code: normalGroupShader });
          const blend = { srcFactor: "one", dstFactor: "one-minus-src-alpha" };
          const normalPipeline = device.createRenderPipeline({
            layout: "auto", vertex: { module: normalModule, entryPoint: "vs_main" },
            fragment: { module: normalModule, entryPoint: "fs_main", targets: [{ format: viewFormat, blend: { color: blend, alpha: blend } }] },
          });
          const uniform = parameters(test.opacity, 0, 0, 0);
          buffers.push(uniform);
          const binding = device.createBindGroup({ layout: normalPipeline.getBindGroupLayout(0), entries: [
            { binding: 0, resource: linearSource.createView({ format: viewFormat }) },
            { binding: 1, resource: device.createSampler({ minFilter: "nearest", magFilter: "nearest" }) },
            { binding: 2, resource: { buffer: uniform } },
          ] });
          const normalCommands = device.createCommandEncoder();
          const normalPass = normalCommands.beginRenderPass({ colorAttachments: [
            { view: linearTarget.createView({ format: viewFormat }), loadOp: "load", storeOp: "store" },
          ] });
          normalPass.setPipeline(normalPipeline);
          normalPass.setBindGroup(0, binding);
          normalPass.draw(6);
          normalPass.end();
          const normalBatch = readback(normalCommands, linearTarget, 1, 1);
          device.queue.submit([normalCommands.finish()]);
          const [hardware] = await pixels(normalBatch);
          const canvas = premultipliedReference(test.backdrop, [{ source: test.source, mode: 0, opacity: test.opacity }]);
          if (hardware.every((c, i) => Math.abs(c - canvas[i]) < 8)) throw Error("linear blend negative control did not distinguish Canvas");
          linearPath = { hardware, canvas };
        }
        const shared = (await pixels(sharedBatch))[1];
        const last = sequence.groups.at(-1);
        const sharedExpected = premultipliedReference(sequence.backdrop,
          sequence.groups.map(({ source }: any) => ({ source, mode: last.mode, opacity: last.opacity })));
        const properSequence = premultipliedReference(sequence.backdrop, sequence.groups);
        const nestedReference = (x: number) => {
          if (x === 0 || x === 3) return nested.backdrop[x].map((c: number, i: number) =>
            i === 3 ? c : Math.round(c * nested.backdrop[x][3] / 255));
          const groupCanvas = context();
          put(groupCanvas, nested.outerBase[x]);
          put(sourceCanvas, nested.innerSource[x]);
          groupCanvas.globalAlpha = nested.inner.opacity;
          groupCanvas.globalCompositeOperation = fixture.modes[nested.inner.mode];
          groupCanvas.drawImage(sourceCanvas.canvas, 0, 0);
          put(reference, nested.backdrop[x]);
          reference.globalAlpha = nested.outer.opacity;
          reference.globalCompositeOperation = fixture.modes[nested.outer.mode];
          reference.drawImage(groupCanvas.canvas, 0, 0);
          const rgba = [...reference.getImageData(0, 0, 1, 1).data];
          return rgba.map((c, i) => i === 3 ? c : Math.round(c * rgba[3] / 255));
        };
        expected.push(
          { name: sequence.name + "/outside", rgba: sequence.untouched },
          { name: sequence.name + "/overlap", rgba: properSequence },
          ...nested.backdrop.map((_: unknown, x: number) => ({ name: nested.name + "/" + x, rgba: nestedReference(x) })),
          { name: sequence.name + "/serialized-outside", rgba: sequence.untouched },
          { name: sequence.name + "/serialized-overlap", rgba: properSequence },
        );
        if (shared.some((value, i) => Math.abs(value - sharedExpected[i]) > 3)) {
          throw Error("shared-parameter negative control did not match final queue write");
        }
        if (shared.every((value, i) => Math.abs(value - properSequence[i]) < 4)) {
          throw Error("shared-parameter negative control did not distinguish the two closures");
        }
        const errors = expected.map(({ name, rgba }: any, i: number) => ({ name, rgba, actual: output[i],
          rgb: Math.max(...rgba.slice(0, 3).map((value: number, channel: number) => Math.abs(value - output[i][channel]))),
          alpha: Math.abs(rgba[3] - output[i][3]) }));
        return { checked: output.length, maxColor: Math.max(...errors.map((e: any) => e.rgb)),
          maxAlpha: Math.max(...errors.map((e: any) => e.alpha)), worst: errors.sort((a: any, b: any) => b.rgb - a.rgb).slice(0, 4),
          sequence: output.slice(-8, -6), nested: output.slice(-6, -2), serial: output.slice(-2),
          linearPath, sharedOverwrite: { observed: shared, properSequence } };
      } finally {
        for (const buffer of buffers) buffer.destroy();
        for (const texture of textures) texture.destroy();
      }
    };
    try {
      const encoded = await run(false);
      const srgb = await run(true);
      const bgraSrgb = await run(true, true);
      const allocationError = await device.popErrorScope();
      const validationError = await device.popErrorScope();
      if (allocationError || validationError) throw Error((allocationError ?? validationError).message);
      return { adapter: { architecture: adapter.info.architecture, vendor: adapter.info.vendor,
        fallback: adapter.info.isFallbackAdapter }, encoded, srgb, bgraSrgb };
    } finally {
      device.destroy();
    }
  }, { shader, fixture, normalGroupShader });
  console.log(JSON.stringify({ browser: browser.version(), sha: createHash("sha256").update(shader).digest("hex"), ...result }));
  assert.ok(result.encoded.maxColor <= 3 && result.encoded.maxAlpha <= 1, JSON.stringify(result.encoded.worst));
  assert.ok(result.srgb.maxColor <= 3 && result.srgb.maxAlpha <= 1, JSON.stringify(result.srgb.worst));
  assert.ok(result.bgraSrgb.maxColor <= 3 && result.bgraSrgb.maxAlpha <= 1, JSON.stringify(result.bgraSrgb.worst));
} finally {
  await browser.close();
}
