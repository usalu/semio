import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { isAbsolute, join, resolve } from "node:path";
import readySchema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧬️schema/wgpu-ready.json" with {type:"json"};
const snippetName = new RegExp(Object.keys(readySchema.properties.files.patternProperties)[0], "u");

export const rendererFiles = ["semio-renderer-wgpu-component_bg.wasm", "semio-renderer-wgpu-component.js"];
export const rendererRoute = name => "/renderer-modules/wgpu/" + name.split("/").map(encodeURIComponent).join("/");
export async function rendererHashes(root, names = rendererFiles) {
  const files = {};
  for (const name of names) { const hash = createHash("sha256"); for await (const chunk of createReadStream(join(root,name))) hash.update(chunk); files[name] = hash.digest("hex"); }
  return files;
}
export function validateWgpuIdentity({pid, after, port, expectedPort, logModified, log, listenerPids, process, previous}) {
  if (!Number.isSafeInteger(pid) || pid <= 0 || !Number.isSafeInteger(after) || after <= 0 || port !== expectedPort || !Number.isSafeInteger(port) || port < 1 || port > 65535 || logModified < after || !log.split(/\r?\n/).some(line => line === `WGPU browser ready: http://127.0.0.1:${port}/?plugin=generation3d` || line === `WGPU browser ready: http://0.0.0.0:${port}/?plugin=generation3d`) || listenerPids.length !== 1 || listenerPids[0] !== pid || process?.pid !== pid || !Number.isSafeInteger(process.startMs) || process.startMs < after - 1000 || (previous && (previous.pid !== process.pid || previous.startMs !== process.startMs))) throw Error("Canonical WGPU listener or fresh serve identity mismatch");
  return process;
}
export function validateWgpuWitness(witness, id, after, hashes) {
  if (witness?.kind !== "wgpu-renderer-current-source-witness" || witness.current !== true || witness.id !== id || !Number.isSafeInteger(witness.started) || !Number.isSafeInteger(witness.finished) || witness.started < after || witness.finished < witness.started || witness.finished > Date.now() || rendererFiles.some(name => !/^[a-f0-9]{64}$/.test(witness.files?.[name] ?? "") || witness.files[name] !== hashes[name])) throw Error("Current run-specific renderer source witness required");
}

/** 🧾️ Binds a mounted module to its renderer's activation receipt identity. */
export function requireCanonicalComponentActivation(renderer, pluginId, activatedDigest, componentDigest, supportDigest) {
  const expected = renderer === "wgpu" && /^[a-f0-9]{64}$/u.test(supportDigest ?? "")
    ? createHash("sha256").update(supportDigest + componentDigest).digest("hex")
    : renderer === "react" ? componentDigest : undefined;
  if (expected === undefined || activatedDigest !== expected) throw Error(`Activation digest differs: ${pluginId}`);
}

/** 📸️ Accepts one closed renderer record from the fresh owned parent log. */
export function parsePreparedWgpuRecord(log, cut, sourceRoot, renderer) {
  const prefix="WGPU prepared source: ", lines=log.split(/\r?\n/u).filter(line=>line.startsWith(prefix));
  if(lines.length!==1 || lines[0].length>2*1024*1024)throw Error("One bounded prepared WGPU source record required");
  const row=JSON.parse(lines[0].slice(prefix.length));
  if(!row || Object.keys(row).sort().join(",")!=="files,renderer,sourceDigest,sourceRoot,version" || row.version!==1 || !/^[a-f0-9]{64}$/u.test(row.sourceDigest) || typeof row.sourceRoot!=="string" || row.sourceRoot.length>256 || !isAbsolute(row.sourceRoot) || resolve(row.sourceRoot)!==row.sourceRoot || typeof row.renderer!=="string" || row.renderer.length>256 || !isAbsolute(row.renderer) || resolve(row.renderer)!==row.renderer || !row.files || typeof row.files!=="object" || Array.isArray(row.files) || Object.keys(row.files).length>2048 || rendererFiles.some(name=>!Object.hasOwn(row.files,name)) || Object.entries(row.files).some(([name,hash])=>name.length>256 || !rendererFiles.includes(name)&&!snippetName.test(name) || typeof hash!=="string" || !/^[a-f0-9]{64}$/u.test(hash)) || cut!==undefined&&row.sourceDigest!==cut || sourceRoot!==undefined&&row.sourceRoot!==sourceRoot || renderer!==undefined&&row.renderer!==renderer)throw Error("Exact prepared WGPU source record required");
  return row;
}
