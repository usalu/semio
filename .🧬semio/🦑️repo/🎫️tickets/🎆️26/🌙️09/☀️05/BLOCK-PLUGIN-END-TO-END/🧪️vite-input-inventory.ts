import { createHash } from "node:crypto";
import { readFileSync, readdirSync } from "node:fs";
import { join, resolve, relative } from "node:path";
import { distributionArtifactInputsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts";
import { frameworkOsEngineDeliveriesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { runtimeAssetStageTrees } from "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts";

const root = process.cwd(), products = resolve(".cache/b/p/m");
const requests = distributionArtifactInputsV1(products, "release", { SEMIO_SITE_ENGINES: "surface,editor,graph" });
const trees = runtimeAssetStageTrees(products, "release");
const engines = frameworkOsEngineDeliveriesV1(products, { version: 1, mode: "release", facet: "distribution" });
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
let errors = 0;
for (const request of requests) {
  const problems: string[] = [], sources: object[] = []; let owner = "", files: string[] = [];
  try {
    const manifest = JSON.parse(readFileSync(join(request.path, ".semio-artifact.json"), "utf8"));
    owner = manifest.owner; files = manifest.files;
    if (manifest.version !== 1 || owner !== request.owner || !Array.isArray(files)) throw Error("manifest owner/version/files mismatch");
    const names = readdirSync(request.path).filter(name => name !== ".semio-artifact.json").sort();
    if (JSON.stringify(names) !== JSON.stringify([...files].sort())) problems.push("manifest entries differ from disk");
    const engine = engines.find(row => row.root === request.path);
    if (engine && engine.files.some(name => !files.includes(name))) problems.push("canonical engine outputs missing");
    let total = 0;
    for (const name of files) { const bytes = readFileSync(join(request.path, name)); total += bytes.byteLength; if (name.endsWith(".wasm") && !Buffer.from(bytes.subarray(0,4)).equals(Buffer.from([0,97,115,109]))) problems.push(`invalid wasm: ${name}`); }
    if (files.length > request.maximumFiles || total > request.maximumBytes) problems.push("request budget exceeded");
    const tree = trees.find(row => row.root === request.path);
    if (tree) {
      if (tree.owner !== owner || JSON.stringify(tree.files.map(row => row.name).sort()) !== JSON.stringify([...files].sort())) problems.push("canonical Canvas file roster mismatch");
      for (const file of tree.files) {
        const source = readFileSync(resolve(root, file.source)), staged = readFileSync(join(tree.root, file.name));
        if (!source.equals(staged)) problems.push(`source bytes differ: ${file.source}`);
        sources.push({ source: file.source, bytes: source.length, sha256: digest(source) });
      }
    }
  } catch (error) { problems.push(error instanceof Error ? error.message : String(error)); }
  errors += problems.length;
  console.log(JSON.stringify({ path: relative(root, request.path), expectedOwner: request.owner, owner, files: files.length, canvasSources: sources, problems }));
}
console.log(JSON.stringify({ count: requests.length, errors }));
if (requests.length !== 11 || errors) process.exitCode = 1;
