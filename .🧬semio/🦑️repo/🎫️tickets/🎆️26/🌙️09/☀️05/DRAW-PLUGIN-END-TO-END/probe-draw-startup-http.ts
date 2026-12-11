/** 🌐️ Measures streamed delivery of the exact published Draw WebAssembly core files. */
import { createHash } from "node:crypto";
import { strict as assert } from "node:assert";

const [origin, component] = Bun.argv.slice(2);
const base = new URL(origin);
assert(["127.0.0.1", "localhost", "[::1]"].includes(base.hostname) && /^[a-f0-9]{64}$/u.test(component));
const names = ["core", "core2", "core3"].map(suffix => `semio_hub_draw_component.${suffix}.wasm`);
const moduleUrl = (file: string) => new URL(["🔌️plugin-modules", "🖍️draw", file].map(encodeURIComponent).join("/"), base);
const request = (url: URL) => fetch(url, { cache: "no-store", signal: AbortSignal.timeout(15000) });
const receipt = async () => {
    const response = await request(moduleUrl("🧾️receipt.json"));
    assert(response.ok);
    const result = await response.json() as { wasmSha256: string };
    assert.equal(result.wasmSha256, component);
};
await receipt();
const samples = [];
for (let run = 0; run < 5; run++) {
    const files = [];
    for (const name of names) {
        const started = performance.now();
        const response = await request(moduleUrl(name));
        assert(response.ok && response.body);
        const headersMs = performance.now() - started;
        const hash = createHash("sha256");
        let bytes = 0;
        for await (const chunk of response.body) {
            bytes += chunk.byteLength;
            hash.update(chunk);
        }
        files.push({ name, bytes, sha256: hash.digest("hex"), headersMs, deliveryAndHashMs: performance.now() - started, contentEncoding: response.headers.get("content-encoding"), contentLength: response.headers.get("content-length") });
    }
    if (samples.length) {
        assert.deepEqual(files.map(file => file.sha256), samples[0].map(file => file.sha256));
    }
    samples.push(files);
}
await receipt();
console.log(JSON.stringify({ component, samples }, null, 2));
