/** 📤️ Diagnoses fleet ingestion of the exact verified Layout optimizer input. */
import assert from "node:assert/strict";
import { createReadStream } from "node:fs";
import { readFile, stat } from "node:fs/promises";
import { join } from "node:path";
const { openOffloadSessionV1, OFFLOAD_POLICY_V1 } = await import(join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts"));

const [stage, cacheRoot] = process.argv.slice(2);
assert(stage && cacheRoot, "The verified stage directory and compiler cache root are required");
const entry = JSON.parse(await readFile(join(stage, "🧾️entry.json"), "utf8"));
const source = entry.files.find((candidate) => candidate.path === "semio_hub_layout_component.core.wasm");
assert(source, "The verified transpile entry must include Layout's primary core");
const file = join(stage, source.path);
assert.equal((await stat(file)).size, source.bytes);
const digest = { hash: source.sha256, size: source.bytes };
const signal = AbortSignal.timeout(OFFLOAD_POLICY_V1.timeouts.uploadMilliseconds);
const session = await openOffloadSessionV1({ root: cacheRoot, workspace: process.cwd(), environment: process.env, signal, queue: true });
if ("decline" in session) throw new Error(`Fleet session declined: ${session.decline}`);
const { content, instance } = session;
if (await content.has(instance, digest.hash, signal)) {
  console.log(`Fleet already holds ${digest.size} bytes for ${digest.hash}`);
} else {
  const started = Date.now();
  let bytes = 0;
  let nextProgress = 16 * 1024 * 1024;
  async function* sourceChunks() {
    for await (const chunk of createReadStream(file, { highWaterMark: 1024 * 1024, signal })) {
      bytes += chunk.byteLength;
      if (bytes >= nextProgress || bytes === digest.size) {
        console.log(`Transport consumed ${bytes}/${digest.size} bytes after ${Date.now() - started} ms`);
        nextProgress += 16 * 1024 * 1024;
      }
      yield chunk;
    }
  }
  await content.write(instance, digest, sourceChunks(), signal, "input");
  assert(await content.has(instance, digest.hash, signal), "Fleet must acknowledge the complete verified input");
  console.log(`Fleet accepted ${digest.size} bytes after ${Date.now() - started} ms`);
}
