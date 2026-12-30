import { test, expect } from "bun:test";
import { strToU8, gzipSync } from "fflate";
import { compileVerifiedGzipParts } from "./verified-chunk-compile.ts";
import cases from "./verified-chunk-cases.json" with { type: "json" };

const wasm = Uint8Array.from([0, ...strToU8("asm"), 1, 0, 0, 0]);
const compressed = gzipSync(wasm);
const payloads = [compressed.slice(0, 10), compressed.slice(10, 20), compressed.slice(20)];
const parts = await Promise.all(payloads.map(async bytes => ({
  path: "/semio-parts/" + Buffer.from(await crypto.subtle.digest("SHA-256", bytes)).toString("hex") + ".gzpart",
  bytes: bytes.length,
})));

test("baseline verifies the whole Prefetch stream before compilation", async () => {
  const blob = Uint8Array.from(compressed);
  const digest = Buffer.from(await crypto.subtle.digest("SHA-256", blob)).toString("hex");
  const phases: string[] = [];
  const module = await compileVerifiedGzipParts([{ path: "/semio-parts/" + digest + ".gzpart", bytes: blob.length }], async () => new Response(blob), new AbortController().signal, "prefetch", phase => phases.push(phase));
  expect(WebAssembly.Module.exports(module)).toEqual([]);
  expect(phases).toEqual(["first-verified", "transfer-verified", "decode-start", "compile-complete"]);
});

for (const row of cases) test(row.name, async () => {
  const controller = new AbortController();
  const phases: string[] = [];
  const job = compileVerifiedGzipParts(parts, async (part, signal) => {
    const index = parts.indexOf(part);
    if ("cancel" in row && row.cancel === index) controller.abort(Error("Cancelled benchmark"));
    signal.throwIfAborted();
    const body = payloads[row.responses[index]!]!.slice();
    if ("corrupt" in row && row.corrupt === index) body[0] = body[0]! ^ 1;
    return new Response("truncate" in row && row.truncate === index ? body.subarray(1) : body);
  }, controller.signal, "overlap", phase => phases.push(phase));
  if (row.accept) {
    expect(WebAssembly.Module.exports(await job)).toEqual([]);
    expect(phases[0]).toBe("first-verified");
    expect(phases.at(-1)).toBe("compile-complete");
    expect(phases).toContain("transfer-verified");
    expect(phases).toContain("decode-start");
  } else {
    await expect(job).rejects.toThrow();
    expect(phases).not.toContain("compile-complete");
  }
});
