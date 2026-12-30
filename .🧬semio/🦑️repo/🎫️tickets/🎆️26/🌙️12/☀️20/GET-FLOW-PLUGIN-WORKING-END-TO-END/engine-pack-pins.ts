/** 📌️ Captures and serves the exact benchmark inputs, independently of a later server response. */
import { createHash } from "node:crypto";

type Pin = { url: string; type: string; bytes: Buffer; sha256: string; hits: number };
type RoutePort = { route(url: RegExp, handler: (route: { fulfill(value: { status: number; contentType: string; body: Buffer }): Promise<unknown> }) => Promise<void>): Promise<unknown> };
export const sha256V1 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

export async function captureEnginePinsV1(origin: URL, helper?: string, read: typeof fetch = fetch): Promise<Pin[]> {
  const specs = [
    ["fixture.json", "application/json"],
    ["graph/framework_os_node_graph.js", "text/javascript"],
    ["graph/framework_os_node_graph_bg.wasm", "application/wasm"],
    ["scene-pack-helper.js", "text/javascript"],
  ] as const;
  const pins: Pin[] = [];
  for (const [path, type] of specs) {
    const url = new URL(path, origin).href;
    let bytes: Buffer;
    if (path === "scene-pack-helper.js") {
      if (helper === undefined) continue;
      bytes = Buffer.from(helper);
    } else {
      const response = await read(url, { redirect: "error" });
      if (!response.ok) throw new Error(`Benchmark input refused: ${url} (${response.status})`);
      bytes = Buffer.from(await response.arrayBuffer());
    }
    pins.push({ url, type, bytes, sha256: sha256V1(bytes), hits: 0 });
  }
  if (new Set(pins.map(pin => pin.url)).size !== pins.length) throw new Error("Benchmark inputs require distinct exact URLs");
  return pins;
}

export async function installEnginePinsV1(page: RoutePort, pins: Pin[]): Promise<void> {
  for (const pin of pins) await page.route(new RegExp(`^${pin.url.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$`), async route => {
    if (sha256V1(pin.bytes) !== pin.sha256) throw new Error(`Benchmark input changed: ${pin.url}`);
    await route.fulfill({ status: 200, contentType: pin.type, body: pin.bytes });
    pin.hits++;
  });
}
export function requireEnginePinHitsV1(pins: Pin[]): void {
  for (const pin of pins) if (!pin.hits) throw new Error(`Benchmark did not execute its pinned input: ${pin.url}`);
}
