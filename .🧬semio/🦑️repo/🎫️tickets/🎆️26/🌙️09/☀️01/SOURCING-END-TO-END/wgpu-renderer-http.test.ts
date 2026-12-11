import { expect, test } from "bun:test";
import { createHash, webcrypto } from "node:crypto";
import { openSync } from "node:fs";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import { join, resolve } from "node:path";

const workspace = process.cwd();
const serverRoot = resolve(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server");
const { createWgpuBrowserConfig, createWgpuRendererReceiptV1, WGPU_RENDERER_RECEIPT_ROUTE } = await import(join(serverRoot, "🟦️.ts"));
const { issueRepositoryScriptProvidersV1 } = await import(resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts"));
const { FONT_ASSET } = await import("@semio-tech/framework-canvas-ts/fonts");
const files = Object.freeze({ "semio-renderer-wgpu-component.js": "export default 17;", "semio-renderer-wgpu-component_bg.wasm": "renderer fixture bytes" });

test("managed WGPU renderer receipt describes the bytes served by guarded route handlers", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  const temporary = await mkdtemp(join(generated, "wgpu-renderer-http-"));
  const handlers: ((request: IncomingMessage, response: ServerResponse, next: () => void) => void)[] = [];
  const server = createServer((request, response) => {
    let nextHandler = 0;
    const next = () => {
      const handle = handlers[nextHandler++];
      if (handle) handle(request, response, next);
      else { response.statusCode = 404; response.end(); }
    };
    next();
  });
  const priorProviders = process.env.SEMIO_SCRIPT_PROVIDERS;
  try {
    issueRepositoryScriptProvidersV1(process.env);
    const compilerRoot = join(temporary,"renderer"), fonts = join(temporary,"fonts"), boot = join(temporary,"boot");
    const admitted = new Map<string,string>();
    await Promise.all([compilerRoot, fonts, boot].map(path => mkdir(path)));
    await writeFile(join(boot,"🟨️.js"), "");
    await writeFile(join(fonts,FONT_ASSET), "");
    for (const [file, bytes] of Object.entries(files)) {
      const path = join(compilerRoot,file);
      await writeFile(path,bytes);
      admitted.set(path,createHash("sha256").update(bytes).digest("hex"));
    }
    const session = { schema:"semio.nx.service/v1" as const, id:"00000000-0000-4000-8000-000000000001", owner:"wgpu:sourcing:prototype", pid:process.pid };
    const receipt = createWgpuRendererReceiptV1(session,"sourcing","prototype",compilerRoot,path => admitted.get(path));
    const config = createWgpuBrowserConfig({
      workspace, root:serverRoot, profile:"prototype", variant:"sourcing", compilerRoot,
      catalog:{version:1,targets:[],hosts:[],playgrounds:[]}, moduleRoot:temporary, capturedFontsRoot:fonts,
      openCapturedFile:(path:string) => admitted.has(path) ? openSync(path,"r") : undefined,
      extensionRoot:temporary, bootRoot:boot, libraryRoot:boot, workerRoot:boot,
      reloadFile:join(temporary,"activation"), assets:[], assetServeMode:"fetch",
      rendererReceipt:receipt,
    });
    const wanted = new Set(["wgpu-renderer-response-receipt", "static-dir-serve/renderer-modules/wgpu"]);
    for (const plugin of config.plugins) if (wanted.has(plugin.name)) plugin.configureServer({ middlewares:{use:handler => handlers.push(handler)} });
    expect(handlers).toHaveLength(2);
    await new Promise<void>((ready,reject) => { server.once("error",reject); server.listen(0,"127.0.0.1",ready); });
    const origin = `http://127.0.0.1:${(server.address() as {port:number}).port}`;
    const fromServer = await fetch(origin+WGPU_RENDERER_RECEIPT_ROUTE);
    expect(fromServer.headers.get("cache-control")).toBe("no-store");
    expect(await fromServer.json()).toEqual(receipt);
    for (const row of receipt.rows) {
      const response = await fetch(origin+row.route);
      expect(response.status).toBe(200);
      expect(Buffer.from(await webcrypto.subtle.digest("SHA-256",await response.arrayBuffer())).toString("hex")).toBe(row.sha256);
    }
    admitted.delete(join(compilerRoot,"semio-renderer-wgpu-component_bg.wasm"));
    expect((await fetch(origin+"/renderer-modules/wgpu/semio-renderer-wgpu-component_bg.wasm")).status).toBe(404);
  } finally {
    if (priorProviders === undefined) delete process.env.SEMIO_SCRIPT_PROVIDERS;
    else process.env.SEMIO_SCRIPT_PROVIDERS = priorProviders;
    server.closeAllConnections();
    await new Promise<void>(done => server.close(() => done()));
    await rm(temporary,{recursive:true,force:true});
  }
});
