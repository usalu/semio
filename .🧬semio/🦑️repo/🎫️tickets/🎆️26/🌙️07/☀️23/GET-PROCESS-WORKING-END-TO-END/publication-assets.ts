import { createHash } from "node:crypto";
import { createReadStream, readdirSync } from "node:fs";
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
      if (sha(new Uint8Array(await response.arrayBuffer())) !== expected) throw new Error(`Preview publication hash mismatch at ${url}`);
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

/** 📦️ Hashes a materialized file without loading it into memory. */
export async function fileSha256(path: string): Promise<string> {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(path)) hash.update(chunk);
  return hash.digest("hex");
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
