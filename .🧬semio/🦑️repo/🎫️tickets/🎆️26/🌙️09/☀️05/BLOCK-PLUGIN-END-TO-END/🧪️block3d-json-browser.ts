import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium } from "playwright";

const entry = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
const relative = "../../../../../..";
const fixture = JSON.parse(await readFile(new URL(`${relative}/../${entry.replace("🟦️.ts", "🧪️tests/🔣️transport/🧫️fixtures/🔣️.json")}`, import.meta.url), "utf8"));
const contract = JSON.parse(await readFile(new URL(`${relative}/../✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🗜️document-zip.json`, import.meta.url), "utf8"));
const build = await Bun.build({ entrypoints: [entry], target: "browser", write: false });
assert.ok(build.success, build.logs.join("\n"));
const code = await build.outputs[0]!.text();
const browser = await chromium.launch({ channel: "chrome" });
try {
  const page = await browser.newPage();
  const actual = await page.evaluate(async ({ code, example, policy }) => {
    const url = URL.createObjectURL(new Blob([code], { type: "text/javascript" }));
    const { block3dSnapshotFromJsonText: read } = await import(url);
    URL.revokeObjectURL(url);
    const valid = structuredClone(example);
    valid.vortices[0].position[0] = { bits: policy.geometryWord };
    const exact = await read(JSON.stringify(valid));
    const exactWord = exact.vortices[0].position[0].bits.toString(16);
    const utf8Source = JSON.stringify({ ...valid, schema: "😀".repeat(policy.utf8Repeat) });
    const text = JSON.stringify({ ...valid, authors: Array.from({ length: policy.projectionRows }, (_, i) => ({
      id: String(i), name: "Semio", email: null,
    })) });
    const schedule = () => new Promise<void>(resolve => setTimeout(resolve, 0));
    const syntax = new AbortController();
    const projection = new AbortController();
    let syntaxRead = 0;
    let projectionRead = 0;
    const total = new TextEncoder().encode(text).length;
    const syntaxResult = await read(utf8Source, {
      signal: syntax.signal,
      onProgress: ({ bytes }: { bytes: number }) => { syntaxRead = bytes; },
      yield: async () => { await schedule(); syntax.abort(); },
    }).catch((error: { code?: string }) => error.code);
    const projectionResult = await read(text, {
      signal: projection.signal,
      onProgress: ({ bytes }: { bytes: number }) => { projectionRead = bytes; },
      yield: async () => {
        await schedule();
        if (projectionRead === total) projection.abort();
      },
    }).catch((error: { code?: string }) => error.code);
    return { exactWord, syntaxResult, projectionResult, syntaxRead, projectionRead, total, rawLength: new TextEncoder().encode(utf8Source).length };
  }, { code, example: fixture.block, policy: contract.jsonReading });
  assert.equal(actual.exactWord, contract.jsonReading.geometryWord);
  assert.equal(actual.syntaxResult, "cancelled");
  assert.equal(actual.projectionResult, "cancelled");
  assert.ok(actual.syntaxRead > 4096 && actual.syntaxRead < actual.rawLength);
  assert.equal(actual.projectionRead, actual.total);
  console.log(`Chromium preserved the signed-zero word, cancelled syntax at ${actual.syntaxRead}/${actual.rawLength} UTF-8 bytes and cancelled projection after ${actual.total} validated bytes.`);
} finally {
  await browser.close();
}
