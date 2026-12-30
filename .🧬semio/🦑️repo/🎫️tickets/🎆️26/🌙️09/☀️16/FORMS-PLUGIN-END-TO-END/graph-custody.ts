/** 🧾️ Exact NodeGraph producer and its published release package. */
import { open, readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const runId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
const producer = "repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/retry-node-graph.ts ";
const owner = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust/Cargo.toml:wasm-package";
const wasm = "framework_os_node_graph_bg.wasm";
const required = ["package.json", "framework_os_node_graph.js", wasm];
const directory = ".cache/b/p/m/browser/release/wasm-packages/0eac234ec2c308c96333b196";
type Run = Readonly<{ id?: unknown; command?: unknown; state?: unknown; exitCode?: unknown }>;

/** 🪪️ Checks the exact normalized producer and its single valid setup receipt. */
export function graphReceiptIdentityV1(id: string, receipt: Run): boolean {
  if (!runId.test(id) || receipt.id !== id || typeof receipt.command !== "string" || !receipt.command.startsWith(producer)) return false;
  return runId.test(receipt.command.slice(producer.length));
}

/** ✅️ Accepts only a successful terminal receipt from that producer. */
export function graphReceiptCompleteV1(id: string, receipt: Run): boolean {
  return graphReceiptIdentityV1(id, receipt) && receipt.state === "finished" && receipt.exitCode === 0;
}

/** 📦️ Checks the owner, required files and core WebAssembly header. */
export function graphPackageValidV1(value: unknown, header: Uint8Array): boolean {
  if (!value || typeof value !== "object" || Array.isArray(value)) return false;
  const row = value as {version?: unknown; owner?: unknown; files?: unknown};
  const files = row.files;
  return row.version === 1 && row.owner === owner && Array.isArray(files) && required.every(file => files.includes(file)) && header.length === 8 && Buffer.from(header).toString("hex") === "0061736d01000000";
}

/** ⏳️ Waits for that exact producer and validates the release package before use. */
export async function waitForGraphReceiptV1(workspace: string, id: string, signal: AbortSignal): Promise<void> {
  if (!runId.test(id)) throw Error("Exact NodeGraph run id required");
  let nextReport = Date.now();
  while (true) {
    signal.throwIfAborted();
    const receipt = JSON.parse(await readFile(join(workspace, ".cache", "f", "runs", id, "run.json"), {encoding: "utf8", signal})) as Run;
    if (!graphReceiptIdentityV1(id, receipt)) throw Error("Exact NodeGraph build owner required");
    if (graphReceiptCompleteV1(id, receipt)) break;
    if (receipt.state !== "running") throw Error(`NodeGraph owner ended with ${receipt.state} (${receipt.exitCode ?? "unknown exit"})`);
    if (Date.now() >= nextReport) { console.log(`Waiting for NodeGraph owner ${id}`); nextReport = Date.now() + 30_000; }
    await delay(5000, undefined, {signal});
  }
  const root = join(workspace, directory);
  const manifest: unknown = JSON.parse(await readFile(join(root, ".semio-artifact.json"), {encoding: "utf8", signal}));
  const handle = await open(join(root, wasm), "r");
  try {
    const header = Buffer.alloc(8), result = await handle.read(header, 0, header.length, 0);
    if (result.bytesRead !== header.length || !graphPackageValidV1(manifest, header)) throw Error("The current NodeGraph package receipt is incomplete or invalid");
  } finally { await handle.close(); }
  signal.throwIfAborted();
}
