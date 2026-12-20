import assert from "node:assert/strict";
import { createReadStream } from "node:fs";
import { readFile, readdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { pathToFileURL } from "node:url";
import { provenanceInputsV1, publicationModuleV1, verifyBimCompilerArtifactV1, verifySourceDigestsV1, withAcceptanceSourceCutV1 } from "./bim-acceptance-runner.mjs";

const modelIo = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io";
export const SUCCESSOR_INPUTS_V1 = [
  modelIo + "/💬️bcf/🦀️.rs",
  modelIo + "/📤️export/🏗️ifc/🧰️writer/🦀️.rs",
];

export async function verifySuccessorSourceV1(workspace, sourceRoot, cut, compiler, sha256, signal, hold) {
  return withAcceptanceSourceCutV1(workspace, sourceRoot, cut, signal, hold, async () => {
    assert.equal(compiler.cancelled, false);
    const inputs = provenanceInputsV1(compiler, sourceRoot, SUCCESSOR_INPUTS_V1);
    verifyBimCompilerArtifactV1(compiler, sha256);
    return verifySourceDigestsV1(sourceRoot, inputs, []);
  });
}

export async function matchingCompilerReceiptV1(log, componentRuns, sourceRoot, sha256) {
  const ids = new Set();
  const lines = createInterface({ input: createReadStream(log), crlfDelay: Infinity });
  for await (const line of lines) {
    for (const match of line.matchAll(/components[\\/]runs[\\/]([A-Za-z0-9_-]+)(?![A-Za-z0-9_-])/gu)) ids.add(match[1]);
  }
  const matches = [];
  for (const id of ids) {
    const directory = join(componentRuns, id, "r", "provenance");
    const names = await readdir(directory).catch(error => {
      if (error.code === "ENOENT") return [];
      throw error;
    });
    for (const name of names) {
      if (!/^cargo-unit-provenance-.*\.json$/u.test(name)) continue;
      const path = join(directory, name);
      const compiler = JSON.parse(await readFile(path, "utf8"));
      if (compiler.schema !== "semio.cargo.provenance-receipt/v1" || compiler.cwd !== sourceRoot || compiler.status !== 0) continue;
      try {
        verifyBimCompilerArtifactV1(compiler, sha256);
      } catch (error) {
        if (error.code !== "ERR_ASSERTION") throw error;
        continue;
      }
      matches.push(path);
    }
  }
  assert.equal(matches.length, 1, `Expected one matching BIM compiler receipt from ${log}, found ${matches.length} among lanes ${[...ids].join(", ")}`);
  return matches[0];
}

export async function componentRunsV1(workspace, environment = process.env) {
  const api = resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts");
  const { machineStateDirectoryV1 } = await import(pathToFileURL(api).href);
  return join(machineStateDirectoryV1(environment) ?? resolve(workspace, ".cache"), "b", "r", "m", "components", "runs");
}

async function main(args) {
  const [run, cut, sourceRoot, port, ...extra] = args;
  assert.equal(extra.length, 0);
  assert.match(run ?? "", /^\d{8}T\d{9}Z-\d+-[a-z\d]+$/u);
  assert.match(cut ?? "", /^[a-f0-9]{64}$/u);
  assert.match(port ?? "", /^[1-9]\d{0,4}$/u);

  const cwd = process.cwd();
  const module = await publicationModuleV1(cwd, { "--publication": "source-cut", "--source-cut": cut });
  let local;
  try {
    local = JSON.parse(await readFile(join(module, "🧾️receipt.json"), "utf8"));
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
    console.log(JSON.stringify({ state: "awaiting-publication", run, cut }));
    process.exit(0);
  }
  assert.equal(local.pluginId, "bim");
  assert.match(local.wasmSha256, /^[a-f0-9]{64}$/u);

  const url = new URL("/🔌️plugin-modules/🏬️bim/🧾️receipt.json", `http://127.0.0.1:${port}`);
  let response;
  try {
    response = await fetch(url, { signal: AbortSignal.timeout(2000) });
  } catch {
    console.log(JSON.stringify({ state: "awaiting-server", run, cut }));
    process.exit(0);
  }
  assert.equal(response.status, 200);
  assert.deepEqual(await response.json(), local);

  const componentRuns = await componentRunsV1(cwd);
  const log = resolve(cwd, ".cache/f/runs", run, "output.log");
  const provenance = await matchingCompilerReceiptV1(log, componentRuns, sourceRoot, local.wasmSha256);
  const compiler = JSON.parse(await readFile(provenance, "utf8"));
  const snapshot = resolve(cwd, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
  const { withExistingCheckoutSnapshotV1 } = await import(pathToFileURL(snapshot).href);
  const controller = new AbortController();
  const interrupt = () => controller.abort(new Error("Publication probe interrupted"));
  process.once("SIGINT", interrupt);
  process.once("SIGTERM", interrupt);
  try {
    const inputs = await verifySuccessorSourceV1(cwd, sourceRoot, cut, compiler, local.wasmSha256, controller.signal, withExistingCheckoutSnapshotV1);
    console.log(JSON.stringify({ state: "ready", run, cut, provenance, sha256: local.wasmSha256, sources: Object.fromEntries(inputs) }));
  } finally {
    process.removeListener("SIGINT", interrupt);
    process.removeListener("SIGTERM", interrupt);
  }
}

if (import.meta.main) await main(process.argv.slice(2));
