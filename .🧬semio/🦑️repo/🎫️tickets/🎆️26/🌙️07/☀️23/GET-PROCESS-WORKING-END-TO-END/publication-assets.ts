import { createHash } from "node:crypto";
import { createReadStream, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

export const sha = (data: Uint8Array | string) => createHash("sha256").update(data).digest("hex");

/** 🌐️ Verifies served bytes, retrying only the local request deadline. */
export async function verifyServedSha256(url: URL, expected: string, timeoutMs = 20_000): Promise<void> {
  const attempts = 3;
  for (let attempt = 1; attempt <= attempts; attempt++) {
    const controller = new AbortController();
    const deadline = new Error(`Local deadline after ${timeoutMs}ms`);
    const timer = setTimeout(() => controller.abort(deadline), timeoutMs);
    try {
      const response = await fetch(url, { signal: controller.signal });
      if (!response.ok) throw new Error(`Preview HTTP ${response.status} at ${url}`);
      const actual = await streamSha256(response.body ?? []);
      controller.signal.throwIfAborted();
      if (actual !== expected) throw new Error(`Preview publication hash mismatch at ${url}`);
      return;
    } catch (error) {
      const timedOut = controller.signal.aborted && (error === deadline || error instanceof Error && (error.name === "AbortError" || error.name === "TimeoutError"));
      if (!timedOut) throw new Error(`Preview verification failed at ${url}: ${error}`, { cause: error });
      if (attempt === attempts) throw new Error(`Preview verification deadline at ${url} after ${attempts} attempts of ${timeoutMs}ms`, { cause: error });
    } finally {
      clearTimeout(timer);
    }
  }
}

/** 🔍️ Keeps the rejected browser descriptor beside the staged inputs for semantic comparison. */
export async function requireProbedDescriptor(
  canonicalPath: string,
  candidate: { pack: Uint8Array; json: string },
  identity: { sourceDigest: string; rawWasmSha256: string; wasmSha256: string },
  diagnostics: string,
): Promise<string> {
  const canonicalSha256 = await fileSha256(canonicalPath);
  const candidateSha256 = sha(candidate.pack);
  if (canonicalSha256 === candidateSha256) return candidateSha256;
  mkdirSync(diagnostics);
  writeFileSync(join(diagnostics, "descriptor.semio"), candidate.pack);
  writeFileSync(join(diagnostics, "descriptor.json"), candidate.json);
  writeFileSync(join(diagnostics, "identity.json"), JSON.stringify({ ...identity, canonicalSha256, candidateSha256 }));
  throw new Error(`Descriptor hash mismatch at ${canonicalPath} (expected ${candidateSha256}, got ${canonicalSha256}); saved rejected descriptor in ${diagnostics}`);
}

async function streamSha256(chunks: AsyncIterable<Uint8Array> | Iterable<Uint8Array>): Promise<string> {
  const hash = createHash("sha256");
  for await (const chunk of chunks) hash.update(chunk);
  return hash.digest("hex");
}

/** 📦️ Hashes a materialized file without loading it into memory. */
export function fileSha256(path: string): Promise<string> {
  return streamSha256(createReadStream(path));
}

/** 🛂️ Requires the descriptor file to match the component's canonical descriptor. */
export async function requireDescriptorSha256(path: string, expected: string): Promise<void> {
  const actual = await fileSha256(path);
  if (actual !== expected) throw new Error("Descriptor hash mismatch at " + path + " (expected " + expected + ", got " + actual + ")");
}

/** 🧾️ Binds each deployed path to its content, excluding the receipt at the root. */
export async function bundleSha256(rootPath: string, receiptFile?: string): Promise<string> {
  const hashes: [string, string][] = [];
  async function visit(directory: string, prefix: string): Promise<void> {
    const entries = readdirSync(directory, { withFileTypes: true })
      .sort((left, right) => left.name < right.name ? -1 : Number(left.name > right.name));
    for (const entry of entries) {
      const path = join(directory, entry.name);
      const name = prefix + entry.name;
      if (name === receiptFile) continue;
      if (entry.isDirectory()) await visit(path, name + "/");
      else if (entry.isFile()) hashes.push([name, await fileSha256(path)]);
      else throw new Error(`Unexpected browser bundle entry: ${name}`);
    }
  }
  await visit(rootPath, "");
  return sha(JSON.stringify(hashes));
}

/** 🧵️ Binds the shared Preview2 imports and actor worker to the same publication. */
export async function browserSupportSha256(vendorPath: string, workerPath: string): Promise<string> {
  return sha(JSON.stringify([await bundleSha256(vendorPath), await fileSha256(workerPath)]));
}
