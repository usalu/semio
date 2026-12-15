import { createServer } from "vite";
import { createHash } from "node:crypto";
import { join } from "node:path";
import assert from "node:assert/strict";
import { readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { activationFilesDigest } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import { artifactFiles } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
const root = join(import.meta.dir, "🗑️generated", "wfc-browser-fonts");
const evidence = await Bun.file(join(root, "component-materialization.json")).json();
const digest = await activationFilesDigest(artifactFiles(join(root, "modules")));
assert.equal(digest, evidence.artifactSha256);
for (const variant of ["bitmap", "grid2d", "grid3d", "wfc2d", "wfc3d"]) assert.equal(readActivationReceipt(join(root, variant, "activation")).plugins[0]?.artifactSha256, digest);
Object.assign(process.env, { SEMIO_BUILD_MODE: "prototype", SEMIO_PLUGIN: "grid3d", VITE_SEMIO_PLUGIN: "grid3d", SEMIO_RENDERER: "react", VITE_SEMIO_RENDERER: "react", SEMIO_VITE_HMR: "0" });
const server = await createServer({ mode: "prototype", configFile: join(import.meta.dir, "wfc-browser-local.ts"), configLoader: "native", optimizeDeps: { noDiscovery: true, include: [] }, server: { host: "127.0.0.1", port: 6097, strictPort: true } });
try {
 await server.listen();
 const response = await fetch("http://127.0.0.1:6097/🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin");
 assert.equal(response.status, 200);
 const bytes = new Uint8Array(await response.arrayBuffer());
 const sha256 = createHash("sha256").update(bytes).digest("hex");
 assert.equal(sha256, evidence.fontSha256);
 console.log(JSON.stringify({ status: response.status, bytes: bytes.length, sha256, artifactSha256: digest, variants: 5 }));
} finally { await Promise.race([server.close(), new Promise(resolve => setTimeout(resolve, 2000))]); }
process.exit(0);
