import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { join } from "node:path";

export const rendererFiles = ["semio-renderer-wgpu-component_bg.wasm", "semio-renderer-wgpu-component.js"];
export async function rendererHashes(root) {
  const files = {};
  for (const name of rendererFiles) { const hash = createHash("sha256"); for await (const chunk of createReadStream(join(root,name))) hash.update(chunk); files[name] = hash.digest("hex"); }
  return files;
}
export function validateWgpuIdentity({pid, after, port, expectedPort, logModified, log, listenerPids, process, previous}) {
  if (!Number.isSafeInteger(pid) || pid <= 0 || !Number.isSafeInteger(after) || after <= 0 || port !== expectedPort || !Number.isSafeInteger(port) || port < 1 || port > 65535 || logModified < after || !log.split(/\r?\n/).some(line => line === `WGPU browser ready: http://127.0.0.1:${port}/?plugin=generation3d` || line === `WGPU browser ready: http://0.0.0.0:${port}/?plugin=generation3d`) || listenerPids.length !== 1 || listenerPids[0] !== pid || process?.pid !== pid || !Number.isSafeInteger(process.startMs) || process.startMs < after - 1000 || (previous && (previous.pid !== process.pid || previous.startMs !== process.startMs))) throw Error("Canonical WGPU listener or fresh serve identity mismatch");
  return process;
}
export function validateWgpuWitness(witness, id, after, hashes) {
  if (witness?.kind !== "wgpu-renderer-current-source-witness" || witness.current !== true || witness.id !== id || !Number.isSafeInteger(witness.started) || !Number.isSafeInteger(witness.finished) || witness.started < after || witness.finished < witness.started || witness.finished > Date.now() || rendererFiles.some(name => !/^[a-f0-9]{64}$/.test(witness.files?.[name] ?? "") || witness.files[name] !== hashes[name])) throw Error("Current run-specific renderer source witness required");
}
