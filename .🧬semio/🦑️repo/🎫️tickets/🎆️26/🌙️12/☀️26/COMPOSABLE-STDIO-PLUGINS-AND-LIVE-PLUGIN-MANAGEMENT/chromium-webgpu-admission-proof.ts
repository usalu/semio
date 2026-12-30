import assert from "node:assert/strict";
import { access } from "node:fs/promises";
import { launchChromium } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
const executablePath = Bun.argv.find(arg => arg.startsWith("--executable="))?.slice("--executable=".length);
if (executablePath) await access(executablePath);
const server = Bun.serve({hostname:"127.0.0.1",port:0,fetch:()=>new Response("<!doctype html><meta charset=utf-8><title>Semio WebGPU probe</title>",{headers:{"Content-Type":"text/html"}})});
try {
  const angle = process.platform === "darwin" ? "metal" : process.platform === "win32" ? "d3d11" : "vulkan";
  const browser = await launchChromium({executablePath,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist",`--use-angle=${angle}`],timeout:10000});
  try {
    const page = await browser.newPage();
    await page.goto(server.url.href,{timeout:10000});
    const result = await page.evaluate(async () => {
      if (!isSecureContext || !navigator.gpu) throw Error("secure WebGPU context unavailable");
      const adapter = await Promise.race([navigator.gpu.requestAdapter(),new Promise<null>(resolve=>setTimeout(()=>resolve(null),5000))]);
      if (!adapter) throw Error("WebGPU adapter unavailable");
      const device = await adapter.requestDevice();
      const source = device.createBuffer({size:4,usage:GPUBufferUsage.COPY_SRC | GPUBufferUsage.COPY_DST});
      const output = device.createBuffer({size:4,usage:GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ});
      device.queue.writeBuffer(source,0,new Uint32Array([0x53454d49]));
      const commands = device.createCommandEncoder();
      commands.copyBufferToBuffer(source,0,output,0,4);
      device.queue.submit([commands.finish()]);
      await output.mapAsync(GPUMapMode.READ);
      const value = new Uint32Array(output.getMappedRange())[0];
      output.unmap();
      device.destroy();
      return value;
    });
    assert.equal(result,0x53454d49);
    console.log("The repository launcher submitted WebGPU work and verified readback through Chromium " + browser.version());
  } finally { await browser.close(); }
} finally { await server.stop(true); }
