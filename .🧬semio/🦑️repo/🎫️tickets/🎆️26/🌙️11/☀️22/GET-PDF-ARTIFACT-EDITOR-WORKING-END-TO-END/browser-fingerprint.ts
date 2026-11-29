import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readdir } from "node:fs/promises";
import { join } from "node:path";

/** 🔎️ Hashes the component factories, binary modules and descriptors used by the PDF browser host. */
export async function productFingerprint(directory: string) {
  const artifacts = (await readdir(directory)).filter(name => name.endsWith(".wasm") || name.endsWith(".js") || name === "🔣️.json" || name === "🛂️.descriptor.semio").sort();
  return Object.fromEntries(await Promise.all(artifacts.map(async name => {
    const hash = createHash("sha256");
    for await (const chunk of createReadStream(join(directory, name))) hash.update(chunk);
    return [name, hash.digest("hex")];
  })));
}
