/** 🔏️ Checks a loopback WGPU endpoint against an externally frozen publication proof. */
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";

const digest = value => createHash("sha256").update(value).digest("hex");
const sha = value => typeof value === "string" && /^[a-f0-9]{64}$/.test(value);
const fixed = ["semio_hub_layout_component.js", "🔣️.json", "🌉️bridge.js", "🟨️.js"];

export async function verifyReconnectPublication(url, environment = process.env, signal) {
  const endpoint = new URL(url);
  if (endpoint.protocol !== "http:" || !["127.0.0.1", "localhost", "[::1]"].includes(endpoint.hostname) || endpoint.username || endpoint.password || endpoint.searchParams.get("plugin") !== "layout") throw Error("A local Layout WGPU endpoint is required");
  const { SEMIO_LAYOUT_MODULE_PROOF: path, SEMIO_LAYOUT_MODULE_PROOF_SHA256: proofSha, SEMIO_WGPU_WORKER_SHA256: worker, SEMIO_WGPU_RENDERER_SHA256: renderer, SEMIO_WGPU_RENDERER_GLUE_SHA256: glue } = environment;
  if (!path || ![proofSha, worker, renderer, glue].every(sha)) throw Error("Frozen Layout module proof and WGPU digests are required");
  const bytes = await readFile(path);
  if (bytes.length > 65536 || digest(bytes) !== proofSha) throw Error("Frozen Layout module proof differs");
  const modules = JSON.parse(bytes.toString("utf8"));
  if (!modules || typeof modules !== "object" || Array.isArray(modules)) throw Error("Invalid Layout module proof");
  const names = Object.keys(modules);
  if (!fixed.every(name => names.includes(name)) || !names.some(name => /^semio_hub_layout_component\.core(?:(?:[2-9]|[1-9][0-9]+))?\.wasm$/.test(name)) || names.some(name => !fixed.includes(name) && !/^semio_hub_layout_component\.core(?:(?:[2-9]|[1-9][0-9]+))?\.wasm$/.test(name)) || names.some(name => !sha(modules[name]))) throw Error("Invalid Layout module proof files");
  const routes = [
    ["/🎞️frame-worker.js/🟨️.js", worker],
    ["/renderer-modules/wgpu/semio-renderer-wgpu-component_bg.wasm", renderer],
    ["/renderer-modules/wgpu/semio-renderer-wgpu-component.js", glue],
    ...names.map(name => ["/🔌️plugin-modules/📏️layout/" + name, modules[name]]),
  ];
  for (const [route, expected] of routes) {
    const response = await fetch(new URL(route, endpoint), { redirect: "error", signal: signal ? AbortSignal.any([signal, AbortSignal.timeout(30000)]) : AbortSignal.timeout(30000) });
    if (!response.ok || !response.body) throw Error("WGPU publication route unavailable: " + route);
    const hash = createHash("sha256");
    let size = 0;
    for await (const chunk of response.body) {
      size += chunk.length;
      if (size > 268435456) throw Error("WGPU publication route exceeds bound: " + route);
      hash.update(chunk);
    }
    if (!size || hash.digest("hex") !== expected) throw Error("WGPU publication differs: " + route);
  }
}
