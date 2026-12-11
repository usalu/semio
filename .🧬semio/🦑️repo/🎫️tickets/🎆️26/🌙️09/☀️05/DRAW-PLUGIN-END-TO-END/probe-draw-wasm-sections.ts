/** 🔍️ Inspects section sizes of the published Draw Wasm core without buffering it. */
import { strict as assert } from "node:assert";

const [origin, component] = Bun.argv.slice(2);
const base = new URL(origin);
assert(["127.0.0.1", "localhost", "[::1]"].includes(base.hostname) && /^[a-f0-9]{64}$/u.test(component));
const url = (file: string) => new URL(["🔌️plugin-modules", "🖍️draw", file].map(encodeURIComponent).join("/"), base);
const request = async (file: string) => {
    const response = await fetch(url(file), { cache: "no-store", signal: AbortSignal.timeout(15000) });
    assert(response.ok && response.body);
    return response;
};
const receipt = async () => assert.equal((await (await request("🧾️receipt.json")).json() as { wasmSha256: string }).wasmSha256, component);
await receipt();
const response = await request("semio_hub_draw_component.core.wasm");
const chunks = response.body!.getReader();
let chunk: Uint8Array = new Uint8Array(), offset = 0, consumed = 0;
const available = async () => {
    while (offset === chunk.length) {
        const next = await chunks.read();
        if (next.done) return false;
        chunk = next.value;
        offset = 0;
    }
    return true;
};
const byte = async () => {
    assert(await available(), "Unexpected end of Wasm core");
    consumed++;
    return chunk[offset++];
};
const length = async () => {
    let value = 0;
    for (let group = 0; group < 5; group++) {
        const part = await byte();
        value += (part & 127) * 2 ** (7 * group);
        if (part < 128) {
            assert(value <= 0xffffffff, "Wasm section field exceeds u32");
            return value;
        }
    }
    throw Error("Invalid Wasm section field");
};
const skipTo = async (end: number) => {
    assert(consumed <= end, "Wasm section field exceeds declared extent");
    while (consumed < end) {
        assert(await available(), "Truncated Wasm section");
        const skip = Math.min(end - consumed, chunk.length - offset);
        consumed += skip;
        offset += skip;
    }
};
for (const expected of [0, 97, 115, 109, 1, 0, 0, 0]) assert.equal(await byte(), expected);
const names = { 1: "type", 2: "import", 3: "function", 4: "table", 5: "memory", 6: "global", 7: "export", 8: "start", 9: "element", 10: "code", 11: "data", 12: "data count", 13: "tag" };
const sections = [];
let code: { functions: number; bodyBytes: number; largestBody: number; buckets: Record<string, { count: number; bytes: number }> } | undefined;
while (await available()) {
    const id = await byte();
    const bytes = await length();
    const end = consumed + bytes;
    let name = names[id as keyof typeof names] ?? String(id);
    if (id === 0) {
        const size = await length();
        assert(consumed <= end, "Custom section has no name");
        assert(size <= 1024 && size <= end - consumed, "Unexpected custom name length");
        const text = new Uint8Array(size);
        for (let index = 0; index < size; index++) text[index] = await byte();
        name = new TextDecoder("utf-8", { fatal: true }).decode(text);
    }
    if (id === 10) {
        const functions = await length();
        code = { functions, bodyBytes: 0, largestBody: 0, buckets: {} };
        for (let index = 0; index < functions; index++) {
            const body = await length();
            assert(consumed + body <= end, "Wasm function exceeds code section");
            const bucket = Math.floor(Math.log2(Math.max(1, body)));
            const range = code.buckets[bucket] ??= { count: 0, bytes: 0 };
            range.count++;
            range.bytes += body;
            code.bodyBytes += body;
            code.largestBody = Math.max(code.largestBody, body);
            await skipTo(consumed + body);
        }
        assert.equal(consumed, end, "Trailing bytes in Wasm code section");
    }
    await skipTo(end);
    sections.push({ id, name, bytes });
}
await receipt();
console.log(JSON.stringify({ component, bytes: consumed, sections, code }, null, 2));
