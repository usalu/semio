import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { join, resolve } from "node:path";

const workspace = process.cwd();
const root = join(workspace, ".cache/b/p/m/vite/release/f1e20c3753d754a8/out");
const owner = "os-dev:local-site:trinity-rewriting:react";
const source = resolve(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/📥️source/🟦️.ts");
const { admitStaticSiteArtifactSourceV1 } = await import(source);
const signal = new AbortController().signal;
const artifact = await admitStaticSiteArtifactSourceV1(root, owner, signal);
if (!artifact.paths.includes("index.html")) throw Error("Native site entry is missing");

const tree = createHash("sha256");
let bytes = 0;
for (const name of [".semio-artifact.json", ...artifact.paths]) {
  const digest = createHash("sha256");
  let size = 0;
  for await (const chunk of createReadStream(join(root, name), { signal })) {
    size += chunk.length;
    digest.update(chunk);
  }
  bytes += size;
  tree.update(JSON.stringify([name, size, digest.digest("hex")]) + "\n");
}
await artifact.recheck();
console.log(JSON.stringify({ root, owner, files: artifact.paths.length, bytes, sha256: tree.digest("hex") }));
