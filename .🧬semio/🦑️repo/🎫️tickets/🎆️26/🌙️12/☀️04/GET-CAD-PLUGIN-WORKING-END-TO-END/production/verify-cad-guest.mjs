/** 🧾️ Binds the locally built CAD component to its finished Cargo run before materializing it. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile, stat } from "node:fs/promises";
import { basename, isAbsolute, resolve } from "node:path";

const [runPath, capturePath, manifest, component] = process.argv.slice(2);
assert.ok(runPath && capturePath && manifest && component, "Pass the run record, Cargo capture, input manifest and component");
const run = JSON.parse(await readFile(runPath, "utf8"));
const capture = JSON.parse(await readFile(capturePath, "utf8"));
assert.equal(run.state, "finished");
assert.equal(run.exitCode, 0);
assert.equal(capture.schema, "semio.cargo.capture/v1");
assert.equal(capture.exit.status, 0);
assert.ok(capture.observation?.units > 0, "Cargo did not finish a complete compiler observation");
assert.ok(capture.command.includes(manifest) && capture.command.includes("wasm32-wasip2") &&
  capture.command.includes("semio-hub-cad-component") && capture.command.includes("--locked"), "Unexpected Cargo invocation");
assert.equal(basename(component), "semio_hub_cad_component.wasm");
const entry = await stat(component);
assert.ok(entry.isFile() && entry.size > 8 && entry.mtimeMs >= run.startedAtMs, "Cargo did not produce a fresh CAD component");
const header = await Bun.file(component).slice(0, 8).arrayBuffer();
assert.deepEqual([...new Uint8Array(header)], [0, 97, 115, 109, 13, 0, 1, 0], "Wasm component header differs");

async function sha256(path) {
  const hasher = createHash("sha256");
  for await (const chunk of createReadStream(path)) hasher.update(chunk);
  return hasher.digest("hex");
}

if (capture.receipt) {
  const path = isAbsolute(capture.receipt.path) ? capture.receipt.path : resolve(capture.receipt.path);
  assert.equal(await sha256(path), capture.receipt.sha256, "The Cargo receipt file differs from its capture");
}
console.log(JSON.stringify({ run: run.id, sourceRoot: capture.sourceRoot, path: component, bytes: entry.size, sha256: await sha256(component) }));
